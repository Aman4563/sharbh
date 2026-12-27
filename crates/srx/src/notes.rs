//! CLI subcommands for `srx journal` and `srx notes` (`design/outliner.md` Wave 1C).
//!
//! Dispatches all graph and file-patch operations over `SocketPlane::Client` to `srxd`.

use crate::client::rpc_call_structured;
use crate::{default_state_dir, print_or_json};
use clap::Subcommand;
use srx_proto::{
    CMD_GRAPH_BACKLINKS, CMD_GRAPH_DATALOG_QUERY, CMD_GRAPH_FORCE_LAYOUT, CMD_GRAPH_NEIGHBORS,
    CMD_GRAPH_PAGE_LIST, CMD_GRAPH_QUERY, CMD_GRAPH_REINDEX_PATH, CMD_GRAPH_RESOLVE_REF,
    CMD_GRAPH_STATUS, CMD_OUTLINER_PATCH_FILE, CMD_PDF_ANNOTATION_LIST, CMD_PDF_ANNOTATION_UPSERT,
    CMD_SRS_DUE_LIST, CMD_SRS_RECORD_REVIEW, CMD_WHITEBOARD_LOAD, CMD_WHITEBOARD_PATCH,
    DatalogResultPreset, GraphBacklinksReq, GraphBacklinksResp, GraphDatalogQueryReq,
    GraphDatalogQueryResp, GraphForceLayoutReq, GraphForceLayoutResp, GraphNeighborsReq,
    GraphNeighborsResp, GraphPageListReq, GraphPageListResp, GraphQueryReq, GraphQueryResp,
    GraphReindexPathReq, GraphReindexPathResp, GraphResolveRefReq, GraphResolveRefResp,
    GraphStatusReq, GraphStatusResp, OutlinerPatchFileReq, OutlinerPatchFileResp, OutlinerPatchOp,
    PdfAnnotationListReq, PdfAnnotationListResp, PdfAnnotationUpsertReq, PdfAnnotationUpsertResp,
    SocketPlane, SrsDueListReq, SrsDueListResp, SrsRating, SrsRecordReviewReq, SrsRecordReviewResp,
    WhiteboardLoadReq, WhiteboardLoadResp, WhiteboardPatchReq, WhiteboardPatchResp,
};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_OUTLINER_FILE_BYTES: usize = 600 * 1024;

/// Subcommands for `srx journal`.
#[derive(Debug, Subcommand)]
pub enum JournalAction {
    /// Show the daily journal path and vault graph status.
    Open {
        #[arg(long)]
        vault: Option<PathBuf>,
        /// Date override formatted as `YYYY-MM-DD` or `YYYY_MM_DD`.
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Append one bullet entry to the daily journal via hash-guarded patch write.
    Append {
        text: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        /// Date override formatted as `YYYY-MM-DD` or `YYYY_MM_DD`.
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Subcommands for `srx notes`.
#[derive(Debug, Subcommand)]
pub enum NotesAction {
    /// Show vault graph status and active lazy worker state.
    Status {
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// List indexed pages and journals in the vault.
    List {
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        namespace: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: u32,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Resolve a `[[page]]` or `((block-uuid))` reference.
    Read {
        target: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// List linked backlinks and optional unlinked FTS5 mentions for a page slug.
    Backlinks {
        slug: String,
        #[arg(long)]
        unlinked: bool,
        #[arg(long, default_value_t = 50)]
        limit: u32,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run a bounded flat `{{query ...}}` expression on the vault graph.
    Query {
        expr: String,
        #[arg(long, default_value_t = 100)]
        limit: u32,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run a stratified `#+BEGIN_QUERY` Datalog query on the vault graph (`0x0818`).
    Datalog {
        expr: String,
        #[arg(long)]
        preset: Option<String>,
        #[arg(long, default_value_t = 100)]
        limit: u32,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Force reindexing of one vault-relative Markdown or Org file (`0x0811`).
    Reindex {
        path: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Toggle/cycle task marker (`TODO -> DOING -> DONE`) on a bullet index via CAS patch write.
    ToggleTask {
        path: String,
        block_idx: usize,
        #[arg(long)]
        later_now: bool,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Load, mutate, or passively import YAML whiteboards (`0x081C..=0x081D`).
    Whiteboard {
        #[command(subcommand)]
        action: WhiteboardCliAction,
    },
    /// List or add PDF annotation sidecar entries (`0x081E..=0x081F`).
    Pdf {
        #[command(subcommand)]
        action: PdfCliAction,
    },
    /// Show 1-2 hop graph neighbors for a page slug.
    Neighbors {
        slug: String,
        #[arg(long, default_value_t = 1)]
        depth: u8,
        #[arg(long, default_value_t = 50)]
        limit: u32,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Spaced-repetition `#card` queue and review commands (`0x0819..=0x081A`).
    Srs {
        #[command(subcommand)]
        action: SrsCliAction,
    },
    /// Compute deterministic force-directed Graph View coordinates (`0x081B`).
    Graph {
        #[arg(long, default_value_t = 200)]
        max_nodes: u32,
        #[arg(long, default_value_t = 600)]
        max_edges: u32,
        #[arg(long, default_value_t = 80)]
        iterations: u16,
        #[arg(long)]
        svg: bool,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Subcommands for `srx notes whiteboard`.
#[derive(Debug, Subcommand)]
pub enum WhiteboardCliAction {
    /// Load a YAML whiteboard by slug (`0x081C`).
    Load {
        slug: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Add one shape (`rect|text|page_embed|block_embed`) to a whiteboard (`0x081D`).
    Add {
        slug: String,
        #[arg(long, default_value = "text")]
        kind: String,
        #[arg(long)]
        label: String,
        #[arg(long, default_value = "")]
        target: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Passively import a Logseq `.edn` whiteboard file into `whiteboards/<slug>.srx-board.yaml`.
    ImportEdn {
        file: PathBuf,
        slug: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Subcommands for `srx notes pdf`.
#[derive(Debug, Subcommand)]
pub enum PdfCliAction {
    /// List annotations from `assets/<stem>.pdf.annot.yaml` (`0x081E`).
    List {
        stem: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Add a highlight or sticky note to `assets/<stem>.pdf.annot.yaml` (`0x081F`).
    Add {
        stem: String,
        #[arg(long, default_value_t = 1)]
        page: u32,
        #[arg(long, default_value = "highlight")]
        kind: String,
        #[arg(long)]
        note: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Subcommands for `srx notes srs`.
#[derive(Debug, Subcommand)]
pub enum SrsCliAction {
    /// List due `#card` items for the vault.
    Due {
        #[arg(long, default_value_t = 25)]
        limit: u32,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Record an `SM-2` review rating (`again|hard|good|easy`) for a card block ID.
    Review {
        block_id: i64,
        rating: String,
        #[arg(long)]
        vault: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

fn resolve_vault_root(vault: Option<PathBuf>) -> Result<PathBuf, String> {
    match vault {
        Some(p) => Ok(p),
        None => std::env::current_dir().map_err(|e| format!("cannot resolve current dir: {e}")),
    }
}

/// Converts a Unix timestamp in seconds into civil `(year, month, day)` in UTC (Howard Hinnant algorithm).
fn unix_secs_to_utc_ymd(secs: u64) -> (i64, u32, u32) {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    (year, m as u32, d as u32)
}

fn read_regular_capped(path: &Path, max_bytes: usize, label: &str) -> Result<Vec<u8>, String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| format!("stat {label}: {e}"))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!("{label} must be a regular non-symlink file"));
    }
    if meta.len() > max_bytes as u64 {
        return Err(format!("{label} exceeds {max_bytes} byte limit"));
    }
    let file = std::fs::File::open(path).map_err(|e| format!("open {label}: {e}"))?;
    let mut bytes = Vec::new();
    file.take((max_bytes as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| format!("read {label}: {e}"))?;
    if bytes.len() > max_bytes {
        return Err(format!("{label} exceeds {max_bytes} byte limit"));
    }
    Ok(bytes)
}

fn local_tz_offset_secs() -> i64 {
    if let Ok(bytes) = std::fs::read("/etc/localtime")
        && bytes.starts_with(b"TZif")
        && let Some(last_nl) = bytes.iter().rposition(|&b| b == b'\n')
        && let Some(prev_nl) = bytes[..last_nl].iter().rposition(|&b| b == b'\n')
        && let Ok(posix_tz) = std::str::from_utf8(&bytes[prev_nl + 1..last_nl])
    {
        let tail =
            posix_tz.trim_start_matches(|c: char| c.is_ascii_alphabetic() || c == '<' || c == '>');
        if !tail.is_empty() {
            let neg = tail.starts_with('-');
            let rest = tail.trim_start_matches(['-', '+']);
            let mut parts = rest.split(|c: char| !c.is_ascii_digit());
            if let Some(hh_s) = parts.next()
                && let Ok(hh) = hh_s.parse::<i64>()
                && hh <= 14
            {
                let mm = parts
                    .next()
                    .and_then(|s| s.parse::<i64>().ok())
                    .filter(|&m| m < 60)
                    .unwrap_or(0);
                // POSIX TZ sign is inverted relative to UTC offset (e.g. IST-5:30 => +05:30).
                let mag = hh * 3600 + mm * 60;
                return if neg { mag } else { -mag };
            }
        }
    }
    0
}

/// Formats `journals/YYYY_MM_DD.md` for an explicit date or current local day (UTC fallback).
pub fn journal_rel_path(date_override: Option<&str>) -> Result<String, String> {
    if let Some(raw) = date_override {
        let normalized = raw.trim().replace('-', "_");
        let parts: Vec<&str> = normalized.split('_').collect();
        if parts.len() != 3
            || parts[0].len() != 4
            || parts[1].len() != 2
            || parts[2].len() != 2
            || !parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(format!(
                "invalid --date '{raw}'; expected YYYY-MM-DD or YYYY_MM_DD"
            ));
        }
        return Ok(format!("journals/{normalized}.md"));
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
        .unwrap_or(0);
    let local_secs = secs.saturating_add(local_tz_offset_secs()).max(0) as u64;
    let (y, m, d) = unix_secs_to_utc_ymd(local_secs);
    Ok(format!("journals/{y:04}_{m:02}_{d:02}.md"))
}

fn is_marked_vault(root: &Path) -> bool {
    std::fs::symlink_metadata(root.join(".srx").join("vault.toml"))
        .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_file())
        || std::fs::symlink_metadata(root.join("logseq").join("config.edn"))
            .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_file())
}

fn emit_json_or_text<T: serde::Serialize>(resp: &T, json: bool, human: &str) -> Result<(), String> {
    let val = serde_json::to_value(resp).map_err(|e| e.to_string())?;
    print_or_json(&val, json, human)
}

/// Executes `srx journal`.
pub fn cmd_journal(action: JournalAction, global_json: bool) -> Result<ExitCode, String> {
    match action {
        JournalAction::Open {
            vault,
            date,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let rel = journal_rel_path(date.as_deref())?;
            let marked = is_marked_vault(&root);
            let status = if marked {
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let req = GraphStatusReq {
                    vault_root: root.to_string_lossy().into_owned(),
                };
                Some(
                    rpc_call_structured::<_, GraphStatusResp>(
                        &dir,
                        SocketPlane::Client,
                        CMD_GRAPH_STATUS,
                        &req,
                    )
                    .map_err(|e| e.to_string())?,
                )
            } else {
                None
            };
            let target = root.join(&rel);
            let content = match std::fs::symlink_metadata(&target) {
                Ok(meta) if !meta.file_type().is_symlink() && meta.file_type().is_file() => {
                    let bytes = read_regular_capped(&target, MAX_OUTLINER_FILE_BYTES, &rel)?;
                    Some(String::from_utf8_lossy(&bytes).into_owned())
                }
                Ok(_) => return Err(format!("journal path is not a regular file: {rel}")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => return Err(format!("stat {rel}: {e}")),
            };
            let payload = serde_json::json!({
                "vault_root": root.to_string_lossy(),
                "journal_rel_path": rel,
                "vault_marked": marked,
                "exists": content.is_some(),
                "content": content,
                "graph_status": status,
            });
            let human = match payload["content"].as_str() {
                Some(body) if !body.is_empty() => format!(
                    "journal: {} (vault_marked={marked})\n{body}",
                    payload["journal_rel_path"].as_str().unwrap_or("")
                ),
                _ => format!(
                    "journal: {} (vault_marked={marked})",
                    payload["journal_rel_path"].as_str().unwrap_or("")
                ),
            };
            print_or_json(&payload, json || global_json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        JournalAction::Append {
            text,
            vault,
            date,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let rel = journal_rel_path(date.as_deref())?;
            let target = root.join(&rel);
            let current_bytes = match std::fs::symlink_metadata(&target) {
                Ok(meta) if !meta.file_type().is_symlink() && meta.file_type().is_file() => {
                    read_regular_capped(&target, MAX_OUTLINER_FILE_BYTES, &rel)?
                }
                Ok(_) => return Err(format!("journal path is not a regular file: {rel}")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                Err(e) => return Err(format!("stat {rel}: {e}")),
            };
            let expected_blake3 = *blake3::hash(&current_bytes).as_bytes();
            let end_byte = current_bytes.len() as u64;
            let prefix = if current_bytes.is_empty() || current_bytes.ends_with(b"\n") {
                ""
            } else {
                "\n"
            };
            let replacement = format!("{prefix}- {text}\n");
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = OutlinerPatchFileReq {
                vault_root: root.to_string_lossy().into_owned(),
                rel_path: rel.clone(),
                expected_blake3,
                edits: vec![OutlinerPatchOp {
                    start_byte: end_byte,
                    end_byte,
                    replacement,
                }],
            };
            let resp: OutlinerPatchFileResp =
                rpc_call_structured(&dir, SocketPlane::Client, CMD_OUTLINER_PATCH_FILE, &req)
                    .map_err(|e| e.to_string())?;
            let human = if resp.conflict {
                format!("journal append conflict on {rel}: reload and retry")
            } else if let Some(diag) = resp.diagnostic.as_deref() {
                format!("journal append paused on {rel}: {diag}")
            } else {
                format!("journal appended to {rel} ({} bytes)", resp.bytes_written)
            };
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(if resp.conflict || resp.diagnostic.is_some() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
    }
}

/// Executes `srx notes`.
pub fn cmd_notes(action: NotesAction, global_json: bool) -> Result<ExitCode, String> {
    match action {
        NotesAction::Status {
            vault,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphStatusResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_STATUS,
                &GraphStatusReq {
                    vault_root: root.to_string_lossy().into_owned(),
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format!(
                "notes status: pages={} blocks={} bullet={} prose={} worker_active={}",
                resp.page_count,
                resp.block_count,
                resp.bullet_page_count,
                resp.prose_page_count,
                resp.worker_active
            );
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        NotesAction::List {
            vault,
            namespace,
            limit,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphPageListResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_PAGE_LIST,
                &GraphPageListReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    namespace_prefix: namespace,
                    cursor: None,
                    limit,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format!("notes list: {} page(s)", resp.pages.len());
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        NotesAction::Read {
            target,
            vault,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphResolveRefResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_RESOLVE_REF,
                &GraphResolveRefReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    ref_expr: target,
                    max_depth: 4,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = match &resp.target {
                Some(t) => format!("{} ({}): {}", t.slug, t.rel_path, t.body_redacted),
                None => resp
                    .diagnostic
                    .clone()
                    .unwrap_or_else(|| "reference not found".to_owned()),
            };
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        NotesAction::Backlinks {
            slug,
            unlinked,
            limit,
            vault,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphBacklinksResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_BACKLINKS,
                &GraphBacklinksReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    target_slug: slug,
                    include_unlinked: unlinked,
                    cursor: None,
                    limit,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format!("notes backlinks: {} hit(s)", resp.hits.len());
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        NotesAction::Query {
            expr,
            limit,
            vault,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphQueryResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_QUERY,
                &GraphQueryReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    query_expr: expr,
                    cursor: None,
                    limit,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = match &resp.diagnostic {
                Some(d) => format!("query diagnostic [{}]: {}", d.code, d.message),
                None => format!("notes query: {} row(s)", resp.rows.len()),
            };
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(if resp.diagnostic.is_some() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        NotesAction::Datalog {
            expr,
            preset,
            limit,
            vault,
            state_dir,
            json,
        } => {
            let parsed_preset = match preset.as_deref() {
                None => None,
                Some(raw) => Some(match raw.to_ascii_lowercase().as_str() {
                    "table" => DatalogResultPreset::Table,
                    "list" => DatalogResultPreset::List,
                    "compact" => DatalogResultPreset::Compact,
                    "count" => DatalogResultPreset::Count,
                    other => {
                        return Err(format!(
                            "invalid --preset '{other}' (expected table|list|compact|count)"
                        ));
                    }
                }),
            };
            let root = resolve_vault_root(vault)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphDatalogQueryResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_DATALOG_QUERY,
                &GraphDatalogQueryReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    query_expr: expr,
                    preset: parsed_preset,
                    limit,
                    cursor: None,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = match &resp.diagnostic {
                Some(d) => format!("datalog diagnostic [{}]: {}", d.code, d.message),
                None => format!(
                    "notes datalog: {} total, {} returned (strata={}, joins={}, depth={})",
                    resp.total_count,
                    resp.rows.len(),
                    resp.strata_used,
                    resp.joins_used,
                    resp.recursive_depth
                ),
            };
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(if resp.diagnostic.is_some() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        NotesAction::Reindex {
            path,
            vault,
            state_dir,
            json,
        } => {
            if !srx_policy::is_safe_vault_rel_path(&path) {
                return Err(format!("unsafe vault relative path: {path}"));
            }
            let root = resolve_vault_root(vault)?;
            let full = root.join(&path);
            let digest = match std::fs::symlink_metadata(&full) {
                Ok(m) if !m.file_type().is_symlink() && m.file_type().is_file() => {
                    let bytes = read_regular_capped(&full, MAX_OUTLINER_FILE_BYTES, &path)?;
                    *blake3::hash(&bytes).as_bytes()
                }
                Ok(_) => return Err(format!("reindex target is not a regular file: {path}")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => [0u8; 32],
                Err(e) => return Err(format!("stat {path}: {e}")),
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphReindexPathResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_REINDEX_PATH,
                &GraphReindexPathReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    rel_path: path.clone(),
                    expected_blake3: digest,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format!(
                "notes reindex {path}: blocks={} links={} props={} removed={} rev={}",
                resp.blocks_indexed,
                resp.links_indexed,
                resp.props_indexed,
                resp.removed,
                resp.graph_rev
            );
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        NotesAction::ToggleTask {
            path,
            block_idx,
            later_now,
            vault,
            state_dir,
            json,
        } => {
            if !srx_policy::is_safe_vault_rel_path(&path) {
                return Err(format!("unsafe vault relative path: {path}"));
            }
            let root = resolve_vault_root(vault)?;
            let full = root.join(&path);
            let bytes = read_regular_capped(&full, MAX_OUTLINER_FILE_BYTES, &path)?;
            let text =
                String::from_utf8(bytes).map_err(|_| format!("{path} must be valid UTF-8"))?;
            let expected_blake3 = *blake3::hash(text.as_bytes()).as_bytes();
            let mut offset = 0usize;
            let mut cur_bullet = 0usize;
            let mut op = None;
            for seg in text.split_inclusive('\n') {
                let no_nl = seg
                    .strip_suffix("\r\n")
                    .or_else(|| seg.strip_suffix('\n'))
                    .unwrap_or(seg);
                let indent_len = no_nl
                    .bytes()
                    .take_while(|&b| b == b' ' || b == b'\t')
                    .count();
                let after = &no_nl[indent_len..];
                if let Some(rest) = after
                    .strip_prefix("- ")
                    .or_else(|| after.strip_prefix("* "))
                {
                    if cur_bullet == block_idx {
                        let body_start = offset + indent_len + 2;
                        let next_op = if later_now {
                            if rest.starts_with("LATER ") {
                                (body_start, body_start + 5, "NOW")
                            } else if rest.starts_with("NOW ") {
                                (body_start, body_start + 3, "DONE")
                            } else if rest.starts_with("DONE ") {
                                (body_start, body_start + 4, "LATER")
                            } else {
                                (body_start, body_start, "LATER ")
                            }
                        } else if rest.starts_with("TODO ") {
                            (body_start, body_start + 4, "DOING")
                        } else if rest.starts_with("DOING ") {
                            (body_start, body_start + 5, "DONE")
                        } else if rest.starts_with("DONE ") {
                            (body_start, body_start + 4, "TODO")
                        } else {
                            (body_start, body_start, "TODO ")
                        };
                        op = Some(OutlinerPatchOp {
                            start_byte: next_op.0 as u64,
                            end_byte: next_op.1 as u64,
                            replacement: next_op.2.to_owned(),
                        });
                        break;
                    }
                    cur_bullet += 1;
                }
                offset += seg.len();
            }
            let Some(patch_op) = op else {
                return Err(format!(
                    "bullet block index {block_idx} not found in {path}"
                ));
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: OutlinerPatchFileResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_OUTLINER_PATCH_FILE,
                &OutlinerPatchFileReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    rel_path: path.clone(),
                    expected_blake3,
                    edits: vec![patch_op],
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format!(
                "notes toggle-task {path}#{block_idx}: conflict={} bytes={}",
                resp.conflict, resp.bytes_written
            );
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(if resp.conflict {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        NotesAction::Whiteboard { action } => match action {
            WhiteboardCliAction::Load {
                slug,
                vault,
                state_dir,
                json,
            } => {
                let root = resolve_vault_root(vault)?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let resp: WhiteboardLoadResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    CMD_WHITEBOARD_LOAD,
                    &WhiteboardLoadReq {
                        vault_root: root.to_string_lossy().into_owned(),
                        slug,
                    },
                )
                .map_err(|e| e.to_string())?;
                let human = format!(
                    "whiteboard {}: exists={} bytes={}",
                    resp.rel_path,
                    resp.exists,
                    resp.yaml_body.len()
                );
                emit_json_or_text(&resp, json || global_json, &human)?;
                Ok(ExitCode::SUCCESS)
            }
            WhiteboardCliAction::Add {
                slug,
                kind,
                label,
                target,
                vault,
                state_dir,
                json,
            } => {
                let parsed_kind = srx_kit::WhiteboardShapeKind::parse(&kind)?;
                let root = resolve_vault_root(vault)?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let current: WhiteboardLoadResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    CMD_WHITEBOARD_LOAD,
                    &WhiteboardLoadReq {
                        vault_root: root.to_string_lossy().into_owned(),
                        slug: slug.clone(),
                    },
                )
                .map_err(|e| e.to_string())?;
                let mut doc = if current.exists {
                    srx_kit::parse_whiteboard_yaml(&current.yaml_body)?
                } else {
                    srx_kit::WhiteboardDocument {
                        version: 1,
                        title: slug.clone(),
                        shapes: Vec::new(),
                    }
                };
                let idx = doc.shapes.len() + 1;
                doc.shapes.push(srx_kit::WhiteboardShape {
                    id: format!("s{idx}"),
                    kind: parsed_kind,
                    x_bp: u16::try_from(500 + ((idx - 1) % 5) * 1800).unwrap_or(8_500),
                    y_bp: u16::try_from(500 + ((idx - 1) / 5) * 1400).unwrap_or(8_500),
                    w_bp: 1_600,
                    h_bp: 900,
                    label,
                    target,
                    from_id: None,
                    to_id: None,
                    color: None,
                });
                let yaml_body = srx_kit::render_whiteboard_yaml(&doc)?;
                let resp: WhiteboardPatchResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    CMD_WHITEBOARD_PATCH,
                    &WhiteboardPatchReq {
                        vault_root: root.to_string_lossy().into_owned(),
                        slug,
                        expected_blake3: current.blake3,
                        yaml_body,
                    },
                )
                .map_err(|e| e.to_string())?;
                let human = format!(
                    "whiteboard {}: shapes={} conflict={} secret_blocked={}",
                    resp.rel_path, resp.shape_count, resp.conflict, resp.secret_blocked
                );
                emit_json_or_text(&resp, json || global_json, &human)?;
                Ok(if resp.conflict || resp.secret_blocked {
                    ExitCode::FAILURE
                } else {
                    ExitCode::SUCCESS
                })
            }
            WhiteboardCliAction::ImportEdn {
                file,
                slug,
                vault,
                state_dir,
                json,
            } => {
                let bytes =
                    read_regular_capped(&file, srx_kit::MAX_WHITEBOARD_BYTES, "whiteboard EDN")?;
                let raw = String::from_utf8(bytes)
                    .map_err(|_| "EDN whiteboard file must be valid UTF-8".to_owned())?;
                let (doc, warnings) = srx_kit::import_logseq_edn_whiteboard(&slug, &raw)?;
                let yaml_body = srx_kit::render_whiteboard_yaml(&doc)?;
                let root = resolve_vault_root(vault)?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let current: WhiteboardLoadResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    CMD_WHITEBOARD_LOAD,
                    &WhiteboardLoadReq {
                        vault_root: root.to_string_lossy().into_owned(),
                        slug: slug.clone(),
                    },
                )
                .map_err(|e| e.to_string())?;
                let resp: WhiteboardPatchResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    CMD_WHITEBOARD_PATCH,
                    &WhiteboardPatchReq {
                        vault_root: root.to_string_lossy().into_owned(),
                        slug,
                        expected_blake3: current.blake3,
                        yaml_body,
                    },
                )
                .map_err(|e| e.to_string())?;
                let payload = serde_json::json!({
                    "patch": resp,
                    "warnings": warnings,
                });
                let human = format!(
                    "whiteboard import-edn: {} shapes={} warnings={}",
                    payload["patch"]["rel_path"].as_str().unwrap_or(""),
                    payload["patch"]["shape_count"].as_u64().unwrap_or(0),
                    warnings.len()
                );
                print_or_json(&payload, json || global_json, &human)?;
                Ok(ExitCode::SUCCESS)
            }
        },
        NotesAction::Pdf { action } => match action {
            PdfCliAction::List {
                stem,
                vault,
                state_dir,
                json,
            } => {
                let root = resolve_vault_root(vault)?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let resp: PdfAnnotationListResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    CMD_PDF_ANNOTATION_LIST,
                    &PdfAnnotationListReq {
                        vault_root: root.to_string_lossy().into_owned(),
                        pdf_stem: stem,
                    },
                )
                .map_err(|e| e.to_string())?;
                let human = format!(
                    "pdf {}: exists={} bytes={}",
                    resp.rel_path,
                    resp.exists,
                    resp.yaml_body.len()
                );
                emit_json_or_text(&resp, json || global_json, &human)?;
                Ok(ExitCode::SUCCESS)
            }
            PdfCliAction::Add {
                stem,
                page,
                kind,
                note,
                vault,
                state_dir,
                json,
            } => {
                let parsed_kind = srx_kit::PdfAnnotKind::parse(&kind)?;
                let root = resolve_vault_root(vault)?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let current: PdfAnnotationListResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    CMD_PDF_ANNOTATION_LIST,
                    &PdfAnnotationListReq {
                        vault_root: root.to_string_lossy().into_owned(),
                        pdf_stem: stem.clone(),
                    },
                )
                .map_err(|e| e.to_string())?;
                let mut sidecar = if current.exists {
                    srx_kit::parse_pdf_annot_yaml(&current.yaml_body)?
                } else {
                    srx_kit::PdfAnnotationSidecar {
                        version: 1,
                        pdf_stem: stem.clone(),
                        annotations: Vec::new(),
                    }
                };
                let idx = sidecar.annotations.len() + 1;
                let color = match parsed_kind {
                    srx_kit::PdfAnnotKind::Highlight => "#f5c542",
                    srx_kit::PdfAnnotKind::StickyNote => "#4aa3ff",
                    srx_kit::PdfAnnotKind::InkStroke => "#ff6b6b",
                };
                sidecar.annotations.push(srx_kit::PdfAnnotation {
                    id: format!("a{idx}"),
                    page: page.max(1),
                    kind: parsed_kind,
                    x_bp: 1_000,
                    y_bp: u16::try_from(1_000 + ((idx - 1) % 8) * 900).unwrap_or(8_200),
                    w_bp: 3_000,
                    h_bp: 500,
                    color: color.to_owned(),
                    note_redacted: note,
                    quote_redacted: None,
                    block_uuid: None,
                });
                let yaml_body = srx_kit::render_pdf_annot_yaml(&sidecar)?;
                let resp: PdfAnnotationUpsertResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    CMD_PDF_ANNOTATION_UPSERT,
                    &PdfAnnotationUpsertReq {
                        vault_root: root.to_string_lossy().into_owned(),
                        pdf_stem: stem,
                        expected_blake3: current.blake3,
                        yaml_body,
                    },
                )
                .map_err(|e| e.to_string())?;
                let human = format!(
                    "pdf {}: annotations={} conflict={} secret_blocked={}",
                    resp.rel_path, resp.annotation_count, resp.conflict, resp.secret_blocked
                );
                emit_json_or_text(&resp, json || global_json, &human)?;
                Ok(if resp.conflict || resp.secret_blocked {
                    ExitCode::FAILURE
                } else {
                    ExitCode::SUCCESS
                })
            }
        },
        NotesAction::Neighbors {
            slug,
            depth,
            limit,
            vault,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphNeighborsResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_NEIGHBORS,
                &GraphNeighborsReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    center_slug: slug,
                    depth,
                    cursor: None,
                    limit,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format!(
                "notes neighbors: {} node(s), {} edge(s)",
                resp.nodes.len(),
                resp.edges.len()
            );
            emit_json_or_text(&resp, json || global_json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        NotesAction::Srs { action } => {
            let now_epoch_s = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
                .unwrap_or(0);
            match action {
                SrsCliAction::Due {
                    limit,
                    vault,
                    state_dir,
                    json,
                } => {
                    let root = resolve_vault_root(vault)?;
                    let dir = state_dir.unwrap_or_else(default_state_dir);
                    let resp: SrsDueListResp = rpc_call_structured(
                        &dir,
                        SocketPlane::Client,
                        CMD_SRS_DUE_LIST,
                        &SrsDueListReq {
                            vault_root: root.to_string_lossy().into_owned(),
                            now_epoch_s,
                            limit,
                            cursor: None,
                        },
                    )
                    .map_err(|e| e.to_string())?;
                    let human = format!(
                        "notes srs due: {} total, {} returned",
                        resp.due_total,
                        resp.cards.len()
                    );
                    emit_json_or_text(&resp, json || global_json, &human)?;
                    Ok(ExitCode::SUCCESS)
                }
                SrsCliAction::Review {
                    block_id,
                    rating,
                    vault,
                    state_dir,
                    json,
                } => {
                    let parsed_rating = match rating.to_ascii_lowercase().as_str() {
                        "again" => SrsRating::Again,
                        "hard" => SrsRating::Hard,
                        "good" => SrsRating::Good,
                        "easy" => SrsRating::Easy,
                        other => {
                            return Err(format!(
                                "invalid rating '{other}' (expected again|hard|good|easy)"
                            ));
                        }
                    };
                    let root = resolve_vault_root(vault)?;
                    let dir = state_dir.unwrap_or_else(default_state_dir);
                    let resp: SrsRecordReviewResp = rpc_call_structured(
                        &dir,
                        SocketPlane::Client,
                        CMD_SRS_RECORD_REVIEW,
                        &SrsRecordReviewReq {
                            vault_root: root.to_string_lossy().into_owned(),
                            block_id,
                            rating: parsed_rating,
                            now_epoch_s,
                        },
                    )
                    .map_err(|e| e.to_string())?;
                    let human = format!(
                        "notes srs review: block={} ease_bp={} interval_days={} reps={}",
                        resp.card.block_id,
                        resp.card.ease_bp,
                        resp.card.interval_days,
                        resp.card.repetitions
                    );
                    emit_json_or_text(&resp, json || global_json, &human)?;
                    Ok(ExitCode::SUCCESS)
                }
            }
        }
        NotesAction::Graph {
            max_nodes,
            max_edges,
            iterations,
            svg,
            vault,
            state_dir,
            json,
        } => {
            let root = resolve_vault_root(vault)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: GraphForceLayoutResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                CMD_GRAPH_FORCE_LAYOUT,
                &GraphForceLayoutReq {
                    vault_root: root.to_string_lossy().into_owned(),
                    max_nodes,
                    max_edges,
                    iterations,
                },
            )
            .map_err(|e| e.to_string())?;
            if svg && !(json || global_json) {
                println!("{}", srx_kit::render_force_graph_svg(&resp, 960, 640));
            } else {
                let human = format!(
                    "notes graph: {} node(s), {} edge(s), {} iter(s), truncated={}",
                    resp.nodes.len(),
                    resp.edges.len(),
                    resp.iterations_run,
                    resp.truncated
                );
                emit_json_or_text(&resp, json || global_json, &human)?;
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_date_conversion_and_journal_rel_path_format() {
        assert_eq!(unix_secs_to_utc_ymd(0), (1970, 1, 1));
        assert_eq!(unix_secs_to_utc_ymd(1_766_707_200), (2025, 12, 26));
        assert_eq!(
            journal_rel_path(Some("2026-12-26")).ok().as_deref(),
            Some("journals/2026_12_26.md")
        );
        assert_eq!(
            journal_rel_path(Some("2026_01_05")).ok().as_deref(),
            Some("journals/2026_01_05.md")
        );
        assert!(journal_rel_path(Some("../bad")).is_err());
        assert!(journal_rel_path(Some("2026-1-5")).is_err());
    }
}
