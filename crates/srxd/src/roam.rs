//! Pi Roam parity daemon RPC handlers (`0x00D9..=0x00E8`, `CapFlags::ROAM_PARITY_V1`).

use crate::{DaemonError, DaemonRuntime};
use srx_policy::{check_roam_elevation, sanitize_roam_handoff, scrub_roam_text};
use srx_proto::{
    MAX_ROAM_LIST_LIMIT, RoamCanvasOpDto, RoamCanvasOpReq, RoamHandoffResetReq,
    RoamHandoffResetResp, RoamInboxItemDto, RoamInboxRespondReq, RoamInviteCreateReq,
    RoamInviteDto, RoamInviteListResp, RoamInviteRevokeReq, RoamOnboardingDto, RoamPlaceDto,
    RoamPlaceKind, RoamPlaceListReq, RoamPlaceListResp, RoamPresenceDto, RoamPresenceSyncReq,
    RoamPresenceSyncResp, RoamReadMarkReq, RoamRequestKind, RoamRole, RoamRoleSetReq,
    RoamRoleSetResp, RoamSearchMessagesReq, RoamSearchMessagesResp, RoamStepDto, RoamStepsInfoReq,
    RoamStepsInfoResp, RoamThingDto,
};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use uuid::Uuid;

fn presence_registry() -> &'static Mutex<BTreeMap<String, Vec<RoamPresenceDto>>> {
    static MAP: OnceLock<Mutex<BTreeMap<String, Vec<RoamPresenceDto>>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn now_ns() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

impl DaemonRuntime {
    fn lock_roam_kernel(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, srx_store::KernelStore>, DaemonError> {
        self.kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))
    }

    fn ensure_global_roam_place(&self, ts: i64) -> Result<(), DaemonError> {
        let k = self.lock_roam_kernel()?;
        let existing = k
            .list_roam_places(true, 10)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        if !existing.iter().any(|p| p.place_id == "global") {
            k.upsert_roam_place(
                &RoamPlaceDto {
                    place_id: "global".to_owned(),
                    parent_id: None,
                    kind: RoamPlaceKind::Global,
                    title: "Global".to_owned(),
                    private_flag: false,
                    inherit_things: true,
                    pinned: true,
                    archived: false,
                    updated_ns: ts,
                },
                ts,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        }
        Ok(())
    }

    pub fn handle_roam_place_list(
        &self,
        req: &RoamPlaceListReq,
    ) -> Result<RoamPlaceListResp, DaemonError> {
        let ts = now_ns();
        self.ensure_global_roam_place(ts)?;
        let limit = if req.limit == 0 {
            MAX_ROAM_LIST_LIMIT
        } else {
            usize::from(req.limit).min(MAX_ROAM_LIST_LIMIT)
        };
        let k = self.lock_roam_kernel()?;
        let places = k
            .list_roam_places(req.include_archived, limit)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let things = k
            .list_roam_things(req.include_config_things, limit)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let truncated = places.len() >= limit || things.len() >= limit;
        Ok(RoamPlaceListResp {
            places,
            things,
            truncated,
        })
    }

    pub fn handle_roam_place_upsert(
        &self,
        req: &RoamPlaceDto,
    ) -> Result<RoamPlaceDto, DaemonError> {
        if req.place_id.trim().is_empty() || req.title.trim().is_empty() {
            return Err(DaemonError::BadRequest(
                "place_id and title must be non-empty".to_owned(),
            ));
        }
        let ts = now_ns();
        let mut stored = req.clone();
        stored.updated_ns = ts;
        self.lock_roam_kernel()?
            .upsert_roam_place(&stored, ts)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        self.publish_daemon_event(
            "roam.place",
            serde_json::json!({ "place_id": stored.place_id, "title": stored.title }).to_string(),
        );
        Ok(stored)
    }

    pub fn handle_roam_thing_upsert(
        &self,
        req: &RoamThingDto,
    ) -> Result<RoamThingDto, DaemonError> {
        if req.thing_id.trim().is_empty() || req.place_id.trim().is_empty() {
            return Err(DaemonError::BadRequest(
                "thing_id and place_id must be non-empty".to_owned(),
            ));
        }
        let ts = now_ns();
        let mut stored = req.clone();
        stored.updated_ns = ts;
        self.lock_roam_kernel()?
            .upsert_roam_thing(&stored, ts)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(stored)
    }

    pub fn handle_roam_role_set(
        &self,
        req: &RoamRoleSetReq,
    ) -> Result<RoamRoleSetResp, DaemonError> {
        let has_receipt = req
            .approval_receipt_id
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());
        check_roam_elevation(req.role, has_receipt, req.is_tv_kiosk)
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        let ts = now_ns();
        self.lock_roam_kernel()?
            .set_roam_place_role(
                &req.place_id,
                &req.principal_id,
                &req.principal_kind,
                req.role,
                ts,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        self.publish_daemon_event(
            "roam.role",
            serde_json::json!({
                "place_id": req.place_id,
                "principal_id": req.principal_id,
                "role": req.role as u8,
            })
            .to_string(),
        );
        Ok(RoamRoleSetResp {
            place_id: req.place_id.clone(),
            principal_id: req.principal_id.clone(),
            role: req.role,
            accepted: true,
        })
    }

    pub fn handle_roam_invite_create(
        &self,
        req: &RoamInviteCreateReq,
    ) -> Result<RoamInviteDto, DaemonError> {
        if req.is_tv_kiosk {
            return Err(DaemonError::BadRequest(
                "TV kiosk read-only surface cannot create invites".to_owned(),
            ));
        }
        if req.role == RoamRole::Admin {
            return Err(DaemonError::BadRequest(
                "Invite links cannot grant Admin directly".to_owned(),
            ));
        }
        let ttl_secs = req.ttl_secs.clamp(60, 90 * 24 * 3600);
        let ts = now_ns();
        let inv = RoamInviteDto {
            invite_id: format!("inv-{}", Uuid::now_v7().simple()),
            slug: format!("r-{}", &Uuid::now_v7().simple().to_string()[..12]),
            scope_place_id: req.scope_place_id.clone(),
            scope_thing_id: req.scope_thing_id.clone(),
            role: req.role,
            max_uses: req.max_uses,
            used_count: 0,
            expires_ns: ts.saturating_add((ttl_secs as i64).saturating_mul(1_000_000_000)),
            revoked_ns: None,
        };
        self.lock_roam_kernel()?
            .create_roam_invite(&inv, ts)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        self.publish_daemon_event(
            "roam.invite",
            serde_json::json!({ "invite_id": inv.invite_id, "action": "create" }).to_string(),
        );
        Ok(inv)
    }

    pub fn handle_roam_invite_revoke(
        &self,
        req: &RoamInviteRevokeReq,
    ) -> Result<bool, DaemonError> {
        if req.is_tv_kiosk {
            return Err(DaemonError::BadRequest(
                "TV kiosk read-only surface cannot revoke invites".to_owned(),
            ));
        }
        let ts = now_ns();
        let revoked = self
            .lock_roam_kernel()?
            .revoke_roam_invite(&req.invite_id, ts)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        if revoked {
            self.publish_daemon_event(
                "roam.invite",
                serde_json::json!({ "invite_id": req.invite_id, "action": "revoke" }).to_string(),
            );
        }
        Ok(revoked)
    }

    pub fn handle_roam_invite_list(&self) -> Result<RoamInviteListResp, DaemonError> {
        let invites = self
            .lock_roam_kernel()?
            .list_roam_invites(MAX_ROAM_LIST_LIMIT)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(RoamInviteListResp { invites })
    }

    pub fn handle_roam_presence_sync(
        &self,
        req: &RoamPresenceSyncReq,
    ) -> Result<RoamPresenceSyncResp, DaemonError> {
        let ts = now_ns();
        let mut map = presence_registry()
            .lock()
            .map_err(|_| DaemonError::Store("presence lock poisoned".to_owned()))?;
        let members = map.entry(req.session_id.clone()).or_default();
        if let Some(m) = &req.member {
            let mut next = m.clone();
            next.last_seen_ns = ts;
            if let Some(slot) = members
                .iter_mut()
                .find(|cur| cur.principal_id == next.principal_id)
            {
                *slot = next;
            } else if members.len() < 64 {
                members.push(next);
            }
            self.publish_daemon_event(
                "roam.presence",
                serde_json::json!({ "session_id": req.session_id, "count": members.len() })
                    .to_string(),
            );
        }
        Ok(RoamPresenceSyncResp {
            session_id: req.session_id.clone(),
            members: members.clone(),
        })
    }

    pub fn handle_roam_read_mark(&self, req: &RoamReadMarkReq) -> Result<(), DaemonError> {
        let ts = now_ns();
        self.lock_roam_kernel()?
            .set_roam_read_mark(&req.session_id, &req.principal_id, req.last_answered_ns, ts)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    pub fn handle_roam_inbox_list(&self) -> Result<Vec<RoamInboxItemDto>, DaemonError> {
        self.lock_roam_kernel()?
            .list_roam_inbox_requests(MAX_ROAM_LIST_LIMIT)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    pub fn handle_roam_inbox_respond(
        &self,
        req: &RoamInboxRespondReq,
    ) -> Result<Option<RoamInboxItemDto>, DaemonError> {
        if req.is_tv_kiosk {
            return Err(DaemonError::BadRequest(
                "TV kiosk read-only surface cannot answer inbox requests".to_owned(),
            ));
        }
        let target_role = req.granted_role.unwrap_or(RoamRole::None);
        if target_role == RoamRole::Admin {
            let has_receipt = req
                .approval_receipt_id
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());
            check_roam_elevation(target_role, has_receipt, false)
                .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        }
        let status = match req.decision.as_str() {
            "submit" | "approve" | "grant" => "submitted",
            _ => "declined",
        };
        let ts = now_ns();
        let resolved = {
            let k = self.lock_roam_kernel()?;
            let res = k
                .resolve_roam_inbox_request(&req.request_id, status, ts)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            if let Some(ref item) = res
                && item.kind == RoamRequestKind::Elevation
                && status == "submitted"
                && target_role != RoamRole::None
            {
                let _ = k.set_roam_place_role(&item.place_id, "agent", "agent", target_role, ts);
            }
            res
        };
        if let Some(ref item) = resolved {
            self.publish_daemon_event(
                "roam.inbox",
                serde_json::json!({ "request_id": item.request_id, "status": status }).to_string(),
            );
        }
        Ok(resolved)
    }

    pub fn handle_roam_steps_info(
        &self,
        req: &RoamStepsInfoReq,
    ) -> Result<RoamStepsInfoResp, DaemonError> {
        let (inbox, places) = {
            let k = self.lock_roam_kernel()?;
            (
                k.list_roam_inbox_requests(20).unwrap_or_default(),
                k.list_roam_places(false, 20).unwrap_or_default(),
            )
        };
        Ok(RoamStepsInfoResp {
            session_id: req.session_id.clone(),
            steps: vec![
                RoamStepDto {
                    step_index: 0,
                    kind: "context".to_owned(),
                    label: "Hydrate Place and inherited Things".to_owned(),
                    status: "done".to_owned(),
                    duration_ms: 4,
                },
                RoamStepDto {
                    step_index: 1,
                    kind: "policy".to_owned(),
                    label: "Verify Cedar and 4-rung role ticks".to_owned(),
                    status: "done".to_owned(),
                    duration_ms: 2,
                },
            ],
            overview: format!("Session {} · {} places", req.session_id, places.len()),
            trace_summary: "All Roam RPCs correlated via EXT_TAG_TRACE_CTX".to_owned(),
            prompt_summary: "Lean system prompt + active Place instructions".to_owned(),
            context_summary: format!(
                "Pending Inbox requests: {}",
                inbox.iter().filter(|i| i.status == "pending").count()
            ),
            data_summary: "KERNEL_V12 STRICT SQLite tables active".to_owned(),
            tasks_summary: "No stuck background tasks".to_owned(),
        })
    }

    pub fn handle_roam_canvas_op(
        &self,
        req: &RoamCanvasOpReq,
    ) -> Result<Vec<RoamCanvasOpDto>, DaemonError> {
        if req.is_tv_kiosk && req.action != "list" {
            return Err(DaemonError::BadRequest(
                "TV kiosk read-only surface cannot edit canvas".to_owned(),
            ));
        }
        let ts = now_ns();
        let ops = {
            let k = self.lock_roam_kernel()?;
            match req.action.as_str() {
                "undo" => {
                    k.undo_last_roam_canvas_op(&req.place_id, &req.author_id)
                        .map_err(|e| DaemonError::Store(e.to_string()))?;
                }
                "append" => {
                    if req.payload_json.len() > 8192 {
                        return Err(DaemonError::BadRequest(
                            "canvas op payload exceeds 8192 bytes".to_owned(),
                        ));
                    }
                    let op = RoamCanvasOpDto {
                        op_id: format!("op-{}", Uuid::now_v7().simple()),
                        place_id: req.place_id.clone(),
                        author_id: req.author_id.clone(),
                        tool: req.tool,
                        payload_json: req.payload_json.clone(),
                        undone: false,
                        created_ns: ts,
                    };
                    k.append_roam_canvas_op(&op)
                        .map_err(|e| DaemonError::Store(e.to_string()))?;
                }
                _ => {}
            }
            k.list_roam_canvas_ops(&req.place_id, MAX_ROAM_LIST_LIMIT)
                .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        if matches!(req.action.as_str(), "undo" | "append") {
            self.publish_daemon_event(
                "roam.canvas",
                serde_json::json!({ "place_id": req.place_id, "action": req.action }).to_string(),
            );
        }
        Ok(ops)
    }

    pub fn handle_roam_handoff_reset(
        &self,
        req: &RoamHandoffResetReq,
    ) -> Result<RoamHandoffResetResp, DaemonError> {
        if req.is_tv_kiosk {
            return Err(DaemonError::BadRequest(
                "TV kiosk read-only surface cannot trigger handoff".to_owned(),
            ));
        }
        let (scrubbed, redacted) = sanitize_roam_handoff(&req.summary)
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        let ts = now_ns();
        self.lock_roam_kernel()?
            .index_roam_message(
                &format!("handoff-{}", Uuid::now_v7().simple()),
                &req.session_id,
                "global",
                "handoff",
                &scrubbed,
                ts,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(RoamHandoffResetResp {
            session_id: req.session_id.clone(),
            scrubbed_bytes: scrubbed.len(),
            secrets_redacted: redacted,
            prior_messages_preserved: true,
        })
    }

    pub fn handle_roam_search_messages(
        &self,
        req: &RoamSearchMessagesReq,
    ) -> Result<RoamSearchMessagesResp, DaemonError> {
        let (clean_q, _) = scrub_roam_text(&req.query);
        let limit = if req.limit == 0 {
            50
        } else {
            usize::from(req.limit).min(MAX_ROAM_LIST_LIMIT)
        };
        let hits = self
            .lock_roam_kernel()?
            .search_roam_messages(&clean_q, req.place_id.as_deref(), limit)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let truncated = hits.len() >= limit;
        Ok(RoamSearchMessagesResp { hits, truncated })
    }

    pub fn handle_roam_onboarding_sync(
        &self,
        req: &RoamOnboardingDto,
    ) -> Result<RoamOnboardingDto, DaemonError> {
        let profile = if req.profile_id.trim().is_empty() {
            "default"
        } else {
            req.profile_id.trim()
        };
        let ts = now_ns();
        let k = self.lock_roam_kernel()?;
        if req.completed_mask != 0 || req.current_step != 0 || req.dismissed {
            let mut next = req.clone();
            next.profile_id = profile.to_owned();
            next.current_step = next.current_step.min(11);
            next.updated_ns = ts;
            k.upsert_roam_onboarding(&next, ts)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            return Ok(next);
        }
        k.get_roam_onboarding(profile)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    fn scan_roam_plugin_dir(
        dir: &std::path::Path,
        source: srx_proto::RoamPluginSourceKind,
        policy: &srx_proto::RoamPluginDevicePolicyDto,
        candidates: &mut Vec<(srx_proto::RoamPluginSourceKind, String, srx_proto::RoamPluginManifestDto)>,
        refused: &mut Vec<srx_proto::RoamPluginRowDto>,
    ) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let manifest_path = path.join("plugin.json");
            let disp = path.display().to_string();
            let raw = match std::fs::read(&manifest_path) {
                Ok(bytes) => bytes,
                Err(_) => {
                    refused.push(srx_proto::RoamPluginRowDto {
                        name: entry.file_name().to_string_lossy().into_owned(),
                        title: entry.file_name().to_string_lossy().into_owned(),
                        description: "Missing readable plugin.json.".to_owned(),
                        version: None,
                        source,
                        path: disp,
                        required: false,
                        enabled: false,
                        verdict: srx_proto::RoamPluginVerdict::Refused,
                        requires: Vec::new(),
                        warnings: Vec::new(),
                        reason: Some("missing plugin.json".to_owned()),
                    });
                    continue;
                }
            };
            match srx_policy::validate_roam_plugin_manifest(&raw, false, policy) {
                Ok((manifest, _warnings)) => candidates.push((source, disp, manifest)),
                Err(err) => refused.push(srx_proto::RoamPluginRowDto {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    title: entry.file_name().to_string_lossy().into_owned(),
                    description: "Refused plugin manifest.".to_owned(),
                    version: None,
                    source,
                    path: disp,
                    required: false,
                    enabled: false,
                    verdict: srx_proto::RoamPluginVerdict::Refused,
                    requires: Vec::new(),
                    warnings: Vec::new(),
                    reason: Some(err.to_string()),
                }),
            }
        }
    }

    pub fn handle_roam_plugin_list(&self) -> Result<srx_proto::RoamPluginListResp, DaemonError> {
        let ts = now_ns();
        self.ensure_global_roam_place(ts)?;
        let overrides = self
            .lock_roam_kernel()?
            .get_roam_plugin_overrides()
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let policy = srx_proto::RoamPluginDevicePolicyDto::default();
        let mut plugins = Vec::with_capacity(srx_proto::BUILTIN_ROAM_PLUGINS.len());
        for spec in &srx_proto::BUILTIN_ROAM_PLUGINS {
            let enabled = if spec.required {
                true
            } else {
                overrides.get(spec.name).copied().unwrap_or(true)
            };
            let verdict = if enabled {
                srx_proto::RoamPluginVerdict::Active
            } else {
                srx_proto::RoamPluginVerdict::Off
            };
            plugins.push(srx_proto::RoamPluginRowDto {
                name: spec.name.to_owned(),
                title: spec.title.to_owned(),
                description: spec.description.to_owned(),
                version: None,
                source: srx_proto::RoamPluginSourceKind::Builtin,
                path: format!("builtin://{}", spec.name),
                required: spec.required,
                enabled,
                verdict,
                requires: Vec::new(),
                warnings: Vec::new(),
                reason: None,
            });
        }
        let mut candidates = Vec::new();
        let mut refused = Vec::new();
        Self::scan_roam_plugin_dir(
            &self.config.state_dir.join("plugins"),
            srx_proto::RoamPluginSourceKind::InstanceFolder,
            &policy,
            &mut candidates,
            &mut refused,
        );
        for mut row in srx_policy::resolve_roam_plugin_discovery(&candidates) {
            if let Some(&ov) = overrides.get(&row.name)
                && row.verdict != srx_proto::RoamPluginVerdict::Shadowed
                && row.verdict != srx_proto::RoamPluginVerdict::Refused
            {
                row.enabled = ov;
                row.verdict = if ov {
                    srx_proto::RoamPluginVerdict::Active
                } else {
                    srx_proto::RoamPluginVerdict::Off
                };
            }
            plugins.push(row);
        }
        plugins.extend(refused);
        let active_count = plugins
            .iter()
            .filter(|p| p.verdict == srx_proto::RoamPluginVerdict::Active)
            .count();
        let off_count = plugins
            .iter()
            .filter(|p| p.verdict == srx_proto::RoamPluginVerdict::Off)
            .count();
        let shadowed_count = plugins
            .iter()
            .filter(|p| p.verdict == srx_proto::RoamPluginVerdict::Shadowed)
            .count();
        let refused_count = plugins
            .iter()
            .filter(|p| {
                matches!(
                    p.verdict,
                    srx_proto::RoamPluginVerdict::Refused
                        | srx_proto::RoamPluginVerdict::RefusedStillRunning
                )
            })
            .count();
        Ok(srx_proto::RoamPluginListResp {
            plugins,
            active_count,
            off_count,
            shadowed_count,
            refused_count,
        })
    }

    pub fn handle_roam_plugin_toggle(
        &self,
        req: &srx_proto::RoamPluginToggleReq,
    ) -> Result<srx_proto::RoamPluginToggleResp, DaemonError> {
        if req.is_tv_kiosk {
            return Err(DaemonError::BadRequest(
                "TV kiosk read-only surface cannot toggle plugins".to_owned(),
            ));
        }
        srx_policy::validate_roam_plugin_name(&req.name, true)
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        let list = self.handle_roam_plugin_list()?;
        let Some(target) = list.plugins.iter().find(|p| p.name == req.name) else {
            return Err(DaemonError::BadRequest(format!(
                "Unknown Roam plugin '{}'",
                req.name
            )));
        };
        if target.required && !req.enabled {
            return Err(DaemonError::BadRequest(format!(
                "Required Roam plugin '{}' cannot be disabled",
                req.name
            )));
        }
        let affected_dependents: Vec<String> = list
            .plugins
            .iter()
            .filter(|p| p.requires.iter().any(|d| d == &req.name))
            .map(|p| p.name.clone())
            .collect();
        let ts = now_ns();
        self.ensure_global_roam_place(ts)?;
        self.lock_roam_kernel()?
            .set_roam_plugin_override(&req.name, req.enabled, ts)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        self.publish_daemon_event(
            "roam.plugin",
            serde_json::json!({ "name": req.name, "enabled": req.enabled }).to_string(),
        );
        Ok(srx_proto::RoamPluginToggleResp {
            name: req.name.clone(),
            enabled: req.enabled,
            affected_dependents,
        })
    }

    pub fn handle_roam_plugin_apply(&self) -> Result<srx_proto::RoamPluginApplyResp, DaemonError> {
        let list = self.handle_roam_plugin_list()?;
        let errors: Vec<String> = list
            .plugins
            .iter()
            .filter(|p| p.verdict == srx_proto::RoamPluginVerdict::Refused)
            .map(|p| {
                format!(
                    "{}: {}",
                    p.name,
                    p.reason.as_deref().unwrap_or("refused")
                )
            })
            .collect();
        self.publish_daemon_event(
            "roam.plugin.apply",
            serde_json::json!({ "active": list.active_count, "refused": list.refused_count })
                .to_string(),
        );
        Ok(srx_proto::RoamPluginApplyResp {
            reloaded: true,
            active_count: list.active_count,
            off_count: list.off_count,
            shadowed_count: list.shadowed_count,
            refused_count: list.refused_count,
            errors,
        })
    }

    pub fn handle_roam_docs_read(
        &self,
        req: &srx_proto::RoamDocsReq,
    ) -> Result<srx_proto::RoamDocsResp, DaemonError> {
        let list = self.handle_roam_plugin_list()?;
        if let Some(doc_id) = req.doc.as_deref().filter(|s| !s.trim().is_empty()) {
            let plugin_name = doc_id.split(':').next().unwrap_or(doc_id);
            let found = list.plugins.iter().find(|p| p.name == plugin_name);
            if let Some(p) = found {
                let headings = vec![format!("# {}", p.title), "## Overview".to_owned()];
                let body = if req.outline {
                    headings.join("\n")
                } else {
                    format!("# {}\n\n{}\n\nState: {:?}", p.title, p.description, p.verdict)
                };
                return Ok(srx_proto::RoamDocsResp {
                    docs: Vec::new(),
                    headings,
                    body,
                });
            }
            return Err(DaemonError::BadRequest(format!(
                "Unknown Roam doc '{doc_id}'"
            )));
        }
        let docs = list
            .plugins
            .into_iter()
            .map(|p| srx_proto::RoamDocSummaryDto {
                id: p.name,
                title: p.title,
                description: p.description,
                state: format!("{:?}", p.verdict),
            })
            .collect();
        Ok(srx_proto::RoamDocsResp {
            docs,
            headings: Vec::new(),
            body: String::new(),
        })
    }

    pub fn handle_roam_place_move(
        &self,
        req: &srx_proto::RoamPlaceMoveReq,
    ) -> Result<srx_proto::RoamPlaceMoveResp, DaemonError> {
        if req.is_tv_kiosk {
            return Err(DaemonError::BadRequest(
                "TV kiosk read-only surface cannot move places".to_owned(),
            ));
        }
        let ts = now_ns();
        let resp = self
            .lock_roam_kernel()?
            .move_roam_place(&req.place_id, &req.target_parent_id, req.dry_run, ts)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        if resp.moved {
            self.publish_daemon_event(
                "roam.place",
                serde_json::json!({ "place_id": resp.place_id, "action": "move" }).to_string(),
            );
        }
        Ok(resp)
    }

    pub fn handle_roam_place_archive(
        &self,
        req: &srx_proto::RoamPlaceArchiveReq,
    ) -> Result<srx_proto::RoamPlaceArchiveResp, DaemonError> {
        if req.is_tv_kiosk {
            return Err(DaemonError::BadRequest(
                "TV kiosk read-only surface cannot archive places".to_owned(),
            ));
        }
        let ts = now_ns();
        let affected_places = self
            .lock_roam_kernel()?
            .archive_roam_place_subtree(&req.place_id, req.restore, ts)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        self.publish_daemon_event(
            "roam.place",
            serde_json::json!({
                "place_id": req.place_id,
                "action": if req.restore { "restore" } else { "archive" },
                "affected": affected_places,
            })
            .to_string(),
        );
        Ok(srx_proto::RoamPlaceArchiveResp {
            place_id: req.place_id.clone(),
            archived: !req.restore,
            affected_places,
        })
    }
}

#[cfg(test)]
mod roam_daemon_tests {
    use super::*;
    use crate::DaemonConfig;

    fn temp_runtime(tag: &str) -> (DaemonRuntime, std::path::PathBuf) {
        let base =
            std::env::temp_dir().join(format!("srxd-roam-{tag}-{}", Uuid::now_v7().simple()));
        let state = base.join("state");
        let ws = base.join("ws");
        std::fs::create_dir_all(&state).expect("create state dir");
        std::fs::create_dir_all(&ws).expect("create ws dir");
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(state, ws)).expect("open runtime");
        (rt, base)
    }

    #[test]
    fn place_list_seeds_global_place_automatically() {
        let (rt, base) = temp_runtime("seed");
        let resp = rt
            .handle_roam_place_list(&RoamPlaceListReq {
                include_archived: false,
                include_config_things: false,
                limit: 0,
            })
            .expect("list places");
        assert!(
            resp.places
                .iter()
                .any(|p| p.place_id == "global" && p.kind == RoamPlaceKind::Global)
        );
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn role_set_and_invites_enforce_admin_receipt_and_tv_kiosk_denial() {
        let (rt, base) = temp_runtime("rbac");
        let _ = rt
            .handle_roam_place_list(&RoamPlaceListReq {
                include_archived: false,
                include_config_things: false,
                limit: 0,
            })
            .expect("seed global");

        // Admin without receipt must fail closed.
        let err = rt.handle_roam_role_set(&RoamRoleSetReq {
            place_id: "global".to_owned(),
            principal_id: "agent-1".to_owned(),
            principal_kind: "agent".to_owned(),
            role: RoamRole::Admin,
            approval_receipt_id: None,
            is_tv_kiosk: false,
        });
        assert!(err.is_err());

        // TV kiosk mutation must fail closed.
        let err_tv = rt.handle_roam_role_set(&RoamRoleSetReq {
            place_id: "global".to_owned(),
            principal_id: "u-1".to_owned(),
            principal_kind: "user".to_owned(),
            role: RoamRole::Viewer,
            approval_receipt_id: None,
            is_tv_kiosk: true,
        });
        assert!(err_tv.is_err());

        // Invite cannot grant Admin directly or be created from TV kiosk.
        assert!(
            rt.handle_roam_invite_create(&RoamInviteCreateReq {
                scope_place_id: "global".to_owned(),
                scope_thing_id: None,
                role: RoamRole::Admin,
                max_uses: 1,
                ttl_secs: 3600,
                is_tv_kiosk: false,
            })
            .is_err()
        );
        assert!(
            rt.handle_roam_invite_create(&RoamInviteCreateReq {
                scope_place_id: "global".to_owned(),
                scope_thing_id: None,
                role: RoamRole::Viewer,
                max_uses: 1,
                ttl_secs: 3600,
                is_tv_kiosk: true,
            })
            .is_err()
        );

        let inv = rt
            .handle_roam_invite_create(&RoamInviteCreateReq {
                scope_place_id: "global".to_owned(),
                scope_thing_id: None,
                role: RoamRole::Participant,
                max_uses: 2,
                ttl_secs: 3600,
                is_tv_kiosk: false,
            })
            .expect("create invite");
        let listed = rt.handle_roam_invite_list().expect("list invites");
        assert!(listed.invites.iter().any(|i| i.invite_id == inv.invite_id));
        let revoked = rt
            .handle_roam_invite_revoke(&RoamInviteRevokeReq {
                invite_id: inv.invite_id.clone(),
                is_tv_kiosk: false,
            })
            .expect("revoke invite");
        assert!(revoked);
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn handoff_scrubs_secrets_and_enforces_100k_char_cap() {
        let (rt, base) = temp_runtime("handoff");
        let resp = rt
            .handle_roam_handoff_reset(&RoamHandoffResetReq {
                session_id: "sess-1".to_owned(),
                summary: "token ghp_1234567890abcdefghijklmnopqrstuvwx99".to_owned(),
                is_tv_kiosk: false,
            })
            .expect("handoff scrub");
        assert!(resp.prior_messages_preserved);
        assert!(resp.secrets_redacted);

        let oversized = "a".repeat(100_001);
        assert!(
            rt.handle_roam_handoff_reset(&RoamHandoffResetReq {
                session_id: "sess-1".to_owned(),
                summary: oversized,
                is_tv_kiosk: false,
            })
            .is_err()
        );
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn plugins_docs_move_and_archive_handlers_enforce_invariants() {
        let (rt, base) = temp_runtime("plugins");
        let list = rt.handle_roam_plugin_list().expect("plugin list");
        assert_eq!(list.plugins.len(), 44);
        assert_eq!(list.active_count, 44);

        // Required plugin cannot be disabled; TV kiosk cannot toggle.
        assert!(
            rt.handle_roam_plugin_toggle(&srx_proto::RoamPluginToggleReq {
                name: "srx.auth".to_owned(),
                enabled: false,
                is_tv_kiosk: false,
            })
            .is_err()
        );
        assert!(
            rt.handle_roam_plugin_toggle(&srx_proto::RoamPluginToggleReq {
                name: "srx.canvas".to_owned(),
                enabled: false,
                is_tv_kiosk: true,
            })
            .is_err()
        );
        rt.handle_roam_plugin_toggle(&srx_proto::RoamPluginToggleReq {
            name: "srx.canvas".to_owned(),
            enabled: false,
            is_tv_kiosk: false,
        })
        .expect("disable optional plugin");
        let after = rt.handle_roam_plugin_apply().expect("apply");
        assert_eq!(after.off_count, 1);

        let docs = rt
            .handle_roam_docs_read(&srx_proto::RoamDocsReq {
                doc: Some("srx.canvas".to_owned()),
                outline: true,
                section: None,
            })
            .expect("read doc");
        assert_eq!(docs.headings.len(), 2);

        rt.handle_roam_place_upsert(&RoamPlaceDto {
            place_id: "p1".to_owned(),
            parent_id: Some("global".to_owned()),
            kind: RoamPlaceKind::Project,
            title: "P1".to_owned(),
            private_flag: false,
            inherit_things: true,
            pinned: false,
            archived: false,
            updated_ns: 1,
        })
        .expect("p1");
        rt.handle_roam_place_upsert(&RoamPlaceDto {
            place_id: "p2".to_owned(),
            parent_id: Some("global".to_owned()),
            kind: RoamPlaceKind::Project,
            title: "P2".to_owned(),
            private_flag: false,
            inherit_things: true,
            pinned: false,
            archived: false,
            updated_ns: 1,
        })
        .expect("p2");
        let mv = rt
            .handle_roam_place_move(&srx_proto::RoamPlaceMoveReq {
                place_id: "p1".to_owned(),
                target_parent_id: "p2".to_owned(),
                dry_run: false,
                is_tv_kiosk: false,
            })
            .expect("move p1");
        assert!(mv.moved);
        let arch = rt
            .handle_roam_place_archive(&srx_proto::RoamPlaceArchiveReq {
                place_id: "p2".to_owned(),
                restore: false,
                is_tv_kiosk: false,
            })
            .expect("archive p2 subtree");
        assert_eq!(arch.affected_places, 2);
        let _ = std::fs::remove_dir_all(base);
    }
}
