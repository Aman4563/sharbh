#![forbid(unsafe_code)]

//! Stateful offline-capable mobile outliner store (`zero srx-editor`, zero `unwrap`/`expect`).

use crate::{MobileError, OfflineDraft, SurfaceKind};
use srx_kit::{OutlinerFrameAction, OutlinerFrameRequest, OutlinerFrameResponse};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher, is_safe_vault_rel_path};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum distinct pages held in the mobile outliner cache.
pub const MAX_MOBILE_OUTLINER_PAGES: usize = 64;
/// Maximum blocks stored per cached mobile outliner page.
pub const MAX_MOBILE_OUTLINER_BLOCKS_PER_PAGE: usize = 256;
/// Maximum accepted query expression byte length.
pub const MAX_MOBILE_OUTLINER_QUERY_BYTES: usize = 4_096;
/// Maximum single block text byte length.
pub const MAX_MOBILE_OUTLINER_BLOCK_BYTES: usize = 4_096;

fn scrub_text(raw: &str) -> String {
    raw.chars()
        .filter(|&c| !c.is_control() && !crate::security::is_bidi_or_invisible_control(c))
        .collect()
}

fn slug_from_rel_path(rel: &str) -> String {
    let file = rel.rsplit('/').next().unwrap_or(rel);
    let stem = file
        .strip_suffix(".md")
        .or_else(|| file.strip_suffix(".org"))
        .unwrap_or(file);
    stem.to_ascii_lowercase()
}

fn extract_wikilinks(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(open) = rest.find("[[") {
        let after = &rest[open + 2..];
        let Some(close) = after.find("]]") else {
            break;
        };
        let target = after[..close].trim().to_ascii_lowercase();
        if !target.is_empty() && !target.contains('/') && !target.contains("..") {
            out.push(target);
        }
        rest = &after[close + 2..];
    }
    out
}

#[derive(Debug, Clone)]
struct MobileOutlinerPage {
    rel_path: String,
    blocks: Vec<String>,
    links: BTreeSet<String>,
}

impl MobileOutlinerPage {
    fn new(rel_path: String) -> Self {
        Self {
            rel_path,
            blocks: Vec::new(),
            links: BTreeSet::new(),
        }
    }

    fn rebuild_links(&mut self) {
        self.links.clear();
        for block in &self.blocks {
            for target in extract_wikilinks(block) {
                self.links.insert(target);
            }
        }
    }
}

/// Bounded in-memory mobile outliner state backing `MobileRequest::OutlinerFrame` and replay.
pub struct MobileOutlinerStore {
    graph_rev: u64,
    active_slug: Option<String>,
    active_rel_path: Option<String>,
    pages: BTreeMap<String, MobileOutlinerPage>,
    secrets: LinearSecretMatcher,
}

impl Default for MobileOutlinerStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MobileOutlinerStore {
    /// Creates an empty mobile outliner store.
    pub fn new() -> Self {
        Self {
            graph_rev: 0,
            active_slug: None,
            active_rel_path: None,
            pages: BTreeMap::new(),
            secrets: LinearSecretMatcher::new(),
        }
    }

    /// Returns the number of cached pages.
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Returns the current graph revision counter.
    pub fn graph_rev(&self) -> u64 {
        self.graph_rev
    }

    /// Returns the blocks stored for `slug`, if present.
    pub fn page_blocks(&self, slug: &str) -> Option<&[String]> {
        self.pages
            .get(&slug.to_ascii_lowercase())
            .map(|p| p.blocks.as_slice())
    }

    fn ensure_page(&mut self, rel_path: &str) -> Result<String, MobileError> {
        if !is_safe_vault_rel_path(rel_path) {
            return Err(MobileError::Codec(format!(
                "unsafe outliner target path: {rel_path}"
            )));
        }
        let slug = slug_from_rel_path(rel_path);
        if !self.pages.contains_key(&slug) {
            if self.pages.len() >= MAX_MOBILE_OUTLINER_PAGES {
                return Err(MobileError::Codec(
                    "mobile outliner page cap reached".to_owned(),
                ));
            }
            self.pages
                .insert(slug.clone(), MobileOutlinerPage::new(rel_path.to_owned()));
        }
        Ok(slug)
    }

    fn count_backlinks(&self, target_slug: &str, include_unlinked: bool) -> (u32, Vec<String>) {
        let mut sources = Vec::new();
        for (src_slug, page) in &self.pages {
            if src_slug == target_slug {
                continue;
            }
            let linked = page.links.contains(target_slug);
            let unlinked = include_unlinked
                && !linked
                && page
                    .blocks
                    .iter()
                    .any(|b| b.to_ascii_lowercase().contains(target_slug));
            if linked || unlinked {
                sources.push(src_slug.clone());
            }
        }
        let count = u32::try_from(sources.len()).unwrap_or(u32::MAX);
        (count, sources)
    }

    fn count_neighbors(&self, center_slug: &str, depth: u8) -> (u32, Vec<String>) {
        let max_depth = depth.clamp(1, 2);
        let mut adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (src, page) in &self.pages {
            for dst in &page.links {
                adj.entry(src.clone()).or_default().insert(dst.clone());
                adj.entry(dst.clone()).or_default().insert(src.clone());
            }
        }
        let mut visited = BTreeSet::new();
        visited.insert(center_slug.to_owned());
        let mut frontier = vec![center_slug.to_owned()];
        let mut found = Vec::new();
        for _ in 0..max_depth {
            let mut next_frontier = Vec::new();
            for node in frontier {
                if let Some(peers) = adj.get(&node) {
                    for peer in peers {
                        if visited.insert(peer.clone()) {
                            found.push(peer.clone());
                            next_frontier.push(peer.clone());
                        }
                    }
                }
            }
            frontier = next_frontier;
        }
        let count = u32::try_from(found.len()).unwrap_or(u32::MAX);
        (count, found)
    }

    fn summary_for_slug(&self, slug: &str, diagnostic: Option<String>) -> OutlinerFrameResponse {
        let rel_path = self.pages.get(slug).map(|p| p.rel_path.clone());
        let blocks_rendered = self
            .pages
            .get(slug)
            .map_or(0, |p| u32::try_from(p.blocks.len()).unwrap_or(u32::MAX));
        let (backlink_count, _) = self.count_backlinks(slug, false);
        let (neighbor_count, _) = self.count_neighbors(slug, 1);
        OutlinerFrameResponse {
            graph_rev: self.graph_rev,
            active_slug: Some(slug.to_owned()),
            rel_path,
            blocks_rendered,
            backlink_count,
            neighbor_count,
            diagnostic,
        }
    }

    fn validate_block_text(&self, raw: &str) -> Result<String, MobileError> {
        if raw.len() > MAX_MOBILE_OUTLINER_BLOCK_BYTES {
            return Err(MobileError::DraftTooLarge {
                bytes: raw.len(),
                max_bytes: MAX_MOBILE_OUTLINER_BLOCK_BYTES,
            });
        }
        if matches!(
            self.secrets.scan(raw.as_bytes()),
            ScrubStatus::SecretFound { .. }
        ) {
            return Err(MobileError::SecretBlocked);
        }
        let clean = scrub_text(raw);
        if clean.trim().is_empty() {
            return Err(MobileError::Codec(
                "outliner block text is empty".to_owned(),
            ));
        }
        Ok(clean)
    }

    /// Executes one cross-surface `OutlinerFrameRequest` against this store.
    pub fn handle_frame(
        &mut self,
        frame: OutlinerFrameRequest,
        surface: SurfaceKind,
    ) -> Result<OutlinerFrameResponse, MobileError> {
        if let Some(target) = frame.target.as_deref()
            && !is_safe_vault_rel_path(target)
        {
            return Err(MobileError::Codec(format!(
                "unsafe outliner target path: {target}"
            )));
        }
        if let Some(expr) = frame.query_expr.as_deref()
            && expr.len() > MAX_MOBILE_OUTLINER_QUERY_BYTES
        {
            return Err(MobileError::Codec(
                "outliner query expression exceeds cap".to_owned(),
            ));
        }

        let is_tv = surface == SurfaceKind::TvKiosk;
        match frame.action {
            OutlinerFrameAction::OpenJournal => {
                let rel = frame
                    .target
                    .unwrap_or_else(|| "journals/today.md".to_owned());
                let slug = self.ensure_page(&rel)?;
                self.active_slug = Some(slug.clone());
                self.active_rel_path = Some(rel);
                let diag = is_tv.then(|| "read-only tv kiosk".to_owned());
                Ok(self.summary_for_slug(&slug, diag))
            }
            OutlinerFrameAction::OpenPage => {
                let rel = frame
                    .target
                    .or_else(|| self.active_rel_path.clone())
                    .unwrap_or_else(|| "pages/index.md".to_owned());
                let slug = self.ensure_page(&rel)?;
                self.active_slug = Some(slug.clone());
                self.active_rel_path = Some(rel);
                let diag = is_tv.then(|| "read-only tv kiosk".to_owned());
                Ok(self.summary_for_slug(&slug, diag))
            }
            OutlinerFrameAction::AppendBlock => {
                if is_tv {
                    return Err(MobileError::TvRemoteConfirmRejected);
                }
                let raw_text = frame.query_expr.unwrap_or_default();
                let clean = self.validate_block_text(&raw_text)?;
                let rel = frame
                    .target
                    .or_else(|| self.active_rel_path.clone())
                    .unwrap_or_else(|| "journals/today.md".to_owned());
                let slug = self.ensure_page(&rel)?;
                let page = self
                    .pages
                    .get_mut(&slug)
                    .ok_or_else(|| MobileError::Codec("outliner page missing".to_owned()))?;
                if page.blocks.len() >= MAX_MOBILE_OUTLINER_BLOCKS_PER_PAGE {
                    return Err(MobileError::Codec(
                        "mobile outliner block cap reached".to_owned(),
                    ));
                }
                page.blocks.push(clean);
                page.rebuild_links();
                self.active_slug = Some(slug.clone());
                self.active_rel_path = Some(rel);
                self.graph_rev = self.graph_rev.saturating_add(1);
                Ok(self.summary_for_slug(&slug, None))
            }
            OutlinerFrameAction::PatchBlock => {
                if is_tv {
                    return Err(MobileError::TvRemoteConfirmRejected);
                }
                let raw_text = frame.query_expr.unwrap_or_default();
                let (maybe_idx, body_raw) = match raw_text.split_once(':') {
                    Some((idx_str, rest)) => match idx_str.trim().parse::<usize>() {
                        Ok(i) => (Some(i), rest),
                        Err(_) => (None, raw_text.as_str()),
                    },
                    None => (None, raw_text.as_str()),
                };
                let clean = self.validate_block_text(body_raw)?;
                let rel = frame
                    .target
                    .or_else(|| self.active_rel_path.clone())
                    .unwrap_or_else(|| "journals/today.md".to_owned());
                let slug = self.ensure_page(&rel)?;
                let page = self
                    .pages
                    .get_mut(&slug)
                    .ok_or_else(|| MobileError::Codec("outliner page missing".to_owned()))?;
                match maybe_idx {
                    Some(idx) if idx < page.blocks.len() => {
                        page.blocks[idx] = clean;
                    }
                    Some(_) => {
                        return Err(MobileError::Codec(
                            "patch block index out of bounds".to_owned(),
                        ));
                    }
                    None => {
                        if let Some(last) = page.blocks.last_mut() {
                            *last = clean;
                        } else {
                            page.blocks.push(clean);
                        }
                    }
                }
                page.rebuild_links();
                self.active_slug = Some(slug.clone());
                self.active_rel_path = Some(rel);
                self.graph_rev = self.graph_rev.saturating_add(1);
                Ok(self.summary_for_slug(&slug, None))
            }
            OutlinerFrameAction::Query => {
                let needle = scrub_text(&frame.query_expr.unwrap_or_default())
                    .trim()
                    .to_ascii_lowercase();
                let cap = usize::try_from(frame.limit).unwrap_or(64).clamp(1, 256);
                let mut matches = Vec::new();
                for (slug, page) in &self.pages {
                    for block in &page.blocks {
                        if needle.is_empty() || block.to_ascii_lowercase().contains(&needle) {
                            matches.push(format!("{slug}: {block}"));
                            if matches.len() >= cap {
                                break;
                            }
                        }
                    }
                    if matches.len() >= cap {
                        break;
                    }
                }
                let matched_count = u32::try_from(matches.len()).unwrap_or(u32::MAX);
                let diag = if matches.is_empty() {
                    Some("0 matches".to_owned())
                } else {
                    let preview: Vec<&str> = matches.iter().take(4).map(String::as_str).collect();
                    Some(preview.join(" | "))
                };
                Ok(OutlinerFrameResponse {
                    graph_rev: self.graph_rev,
                    active_slug: self.active_slug.clone(),
                    rel_path: self.active_rel_path.clone(),
                    blocks_rendered: matched_count,
                    backlink_count: 0,
                    neighbor_count: 0,
                    diagnostic: diag,
                })
            }
            OutlinerFrameAction::Backlinks => {
                let slug = frame
                    .target
                    .as_deref()
                    .map(slug_from_rel_path)
                    .or_else(|| self.active_slug.clone())
                    .unwrap_or_default();
                let (backlink_count, sources) = self.count_backlinks(&slug, frame.include_unlinked);
                let diag = if sources.is_empty() {
                    None
                } else {
                    let preview: Vec<&str> = sources.iter().take(8).map(String::as_str).collect();
                    Some(format!("backlinks: {}", preview.join(", ")))
                };
                Ok(OutlinerFrameResponse {
                    graph_rev: self.graph_rev,
                    active_slug: (!slug.is_empty()).then_some(slug.clone()),
                    rel_path: self.pages.get(&slug).map(|p| p.rel_path.clone()),
                    blocks_rendered: self
                        .pages
                        .get(&slug)
                        .map_or(0, |p| u32::try_from(p.blocks.len()).unwrap_or(u32::MAX)),
                    backlink_count,
                    neighbor_count: self.count_neighbors(&slug, 1).0,
                    diagnostic: diag,
                })
            }
            OutlinerFrameAction::Neighbors => {
                let slug = frame
                    .target
                    .as_deref()
                    .map(slug_from_rel_path)
                    .or_else(|| self.active_slug.clone())
                    .unwrap_or_default();
                let (neighbor_count, peers) = self.count_neighbors(&slug, frame.depth);
                let diag = if peers.is_empty() {
                    None
                } else {
                    let preview: Vec<&str> = peers.iter().take(8).map(String::as_str).collect();
                    Some(format!("neighbors: {}", preview.join(", ")))
                };
                Ok(OutlinerFrameResponse {
                    graph_rev: self.graph_rev,
                    active_slug: (!slug.is_empty()).then_some(slug.clone()),
                    rel_path: self.pages.get(&slug).map(|p| p.rel_path.clone()),
                    blocks_rendered: self
                        .pages
                        .get(&slug)
                        .map_or(0, |p| u32::try_from(p.blocks.len()).unwrap_or(u32::MAX)),
                    backlink_count: self.count_backlinks(&slug, false).0,
                    neighbor_count,
                    diagnostic: diag,
                })
            }
        }
    }

    /// Applies one replayed offline outliner draft if it does not require approval.
    pub fn apply_replayed_draft(
        &mut self,
        draft: &OfflineDraft,
    ) -> Result<Option<OutlinerFrameResponse>, MobileError> {
        if draft.requires_approval {
            return Ok(None);
        }
        let Some(rel_path) = draft.target_rel_path.as_deref() else {
            return Ok(None);
        };
        let clean = self.validate_block_text(&draft.body)?;
        let slug = self.ensure_page(rel_path)?;
        let page = self
            .pages
            .get_mut(&slug)
            .ok_or_else(|| MobileError::Codec("outliner page missing".to_owned()))?;
        if page.blocks.len() >= MAX_MOBILE_OUTLINER_BLOCKS_PER_PAGE {
            return Err(MobileError::Codec(
                "mobile outliner block cap reached".to_owned(),
            ));
        }
        page.blocks.push(clean);
        page.rebuild_links();
        self.active_slug = Some(slug.clone());
        self.active_rel_path = Some(rel_path.to_owned());
        self.graph_rev = self.graph_rev.saturating_add(1);
        Ok(Some(self.summary_for_slug(
            &slug,
            Some("replayed offline draft".to_owned()),
        )))
    }
}
