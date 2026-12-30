//! Admin-only tighten-only policy bundle reload RPC (`CMD_POLICY_BUNDLE_RELOAD`).

#[cfg(unix)]
mod unix_tests {
    use ed25519_dalek::SigningKey;
    use sha2::{Digest, Sha256};
    use srx_kernel::AuditCategory;
    use srx_policy::{
        ActionRisk, AgentMode, OrgQuorumTrustRoot, PolicyContext, PolicyDecision, PolicyRequest,
        PolicyVerdict, SurfaceKind, sign_org_mdm_v2,
    };
    use srx_proto::{
        AutonomyMode, CMD_ORG_MDM_RELOAD, CMD_POLICY_BUNDLE_RELOAD, CMD_POLICY_EVAL, EgressTier,
        LocalRpcClient, OrgMdmEnvelopeV2, PolicyBundleReloadReq, PolicyBundleReloadResp,
        RpcEnvelope, SandboxTier, SessionId, SocketPlane, TrustRank,
    };
    use srx_store::AuditStore;
    use srxd::{
        DAEMON_PROTO_VERSION, DaemonConfig, DaemonError, DaemonRuntime, server::serve_daemon,
    };
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::Notify;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const FORBID_WRITE: &str = r#"
forbid (
    principal,
    action == Srx::Action::"WriteFile",
    resource
) when {
    principal is Srx::Agent
};
"#;

    const PERMIT_WRITE: &str = r#"
permit (
    principal,
    action == Srx::Action::"WriteFile",
    resource
) when {
    principal is Srx::Agent
};
"#;

    const FORBID_PUSH: &str = r#"
forbid (
    principal,
    action == Srx::Action::"ForcePush",
    resource
) when {
    principal is Srx::Agent
};
"#;

    struct Fixture {
        base: PathBuf,
        state_dir: PathBuf,
        rt: Arc<DaemonRuntime>,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    fn fixture(tag: &str) -> Result<Fixture, Box<dyn std::error::Error>> {
        // Short names keep the socket paths below `SUN_LEN`.
        let base = std::env::temp_dir().join(format!("pb-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;
        let rt = Arc::new(DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir,
        ))?);
        Ok(Fixture {
            base,
            state_dir,
            rt,
        })
    }

    fn sha256_hex(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn bundle_req(bundle: &str) -> PolicyBundleReloadReq {
        PolicyBundleReloadReq {
            bundle: bundle.to_owned(),
            bundle_sha256: sha256_hex(bundle.as_bytes()),
        }
    }

    fn envelope<T: serde::Serialize>(
        kind: u16,
        payload: &T,
    ) -> Result<RpcEnvelope, Box<dyn std::error::Error>> {
        Ok(RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind,
            body_bytes: serde_json::to_vec(payload)?,
            ext_bytes: Vec::new(),
        })
    }

    fn reload(
        rt: &DaemonRuntime,
        plane: SocketPlane,
        req: &PolicyBundleReloadReq,
    ) -> Result<Result<PolicyBundleReloadResp, DaemonError>, Box<dyn std::error::Error>> {
        match rt.handle_rpc(plane, &envelope(CMD_POLICY_BUNDLE_RELOAD, req)?) {
            Ok((bytes, shutdown)) => {
                assert!(!shutdown);
                Ok(Ok(serde_json::from_slice(&bytes)?))
            }
            Err(err) => Ok(Err(err)),
        }
    }

    fn write_request() -> PolicyRequest {
        PolicyRequest {
            principal_type: "Agent".to_owned(),
            principal_id: "agent-1".to_owned(),
            action: "WriteFile".to_owned(),
            resource_type: "Repo".to_owned(),
            resource_id: "workspace".to_owned(),
            context: PolicyContext {
                session_id: SessionId([0u8; 16]),
                agent_mode: AgentMode::Build,
                autonomy_mode: AutonomyMode::PairXp,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier: EgressTier::AirgapLocal,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                target_is_pinned_llm_provider: false,
                source_trust_rank: TrustRank::ToolOutput,
                action_risk: ActionRisk::LocalStateWrite,
                human_approved: false,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: false,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: SurfaceKind::Cli,
                peer_role: "Operator".to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        }
    }

    fn write_forbidden(rt: &DaemonRuntime) -> Result<bool, Box<dyn std::error::Error>> {
        let (bytes, _) = rt.handle_rpc(
            SocketPlane::Client,
            &envelope(CMD_POLICY_EVAL, &write_request())?,
        )?;
        let decision: PolicyDecision = serde_json::from_slice(&bytes)?;
        Ok(matches!(decision.verdict, PolicyVerdict::Forbid { .. }))
    }

    fn bundle_rows(state_dir: &Path) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
        let store = AuditStore::open_read_only(&state_dir.join("srx-audit.db"))?;
        let mut rows = Vec::new();
        for event in store.recent_events(200, Some(AuditCategory::PolicyDecision))? {
            let payload: serde_json::Value = serde_json::from_str(&event.payload_jcs)?;
            if payload["event"] == "policy_bundle_reload" {
                rows.push(payload);
            }
        }
        Ok(rows)
    }

    #[test]
    fn worker_and_client_planes_cannot_reload_a_bundle() -> TestResult {
        let fx = fixture("planes")?;
        for plane in [SocketPlane::Worker, SocketPlane::Client] {
            let outcome = reload(&fx.rt, plane, &bundle_req(FORBID_WRITE))?;
            assert!(
                matches!(
                    outcome,
                    Err(DaemonError::UnauthorizedPlane(code)) if code == CMD_POLICY_BUNDLE_RELOAD
                ),
                "{plane:?}: {outcome:?}"
            );
        }
        assert!(!write_forbidden(&fx.rt)?);
        assert!(bundle_rows(&fx.state_dir)?.is_empty());
        Ok(())
    }

    #[test]
    fn wrong_digest_and_permit_overlay_fail_and_are_audited() -> TestResult {
        let fx = fixture("reject")?;
        let wrong = PolicyBundleReloadReq {
            bundle: FORBID_WRITE.to_owned(),
            bundle_sha256: sha256_hex(b"something else"),
        };
        let outcome = reload(&fx.rt, SocketPlane::Admin, &wrong)?;
        assert!(
            matches!(&outcome, Err(DaemonError::Policy(m)) if m.contains("digest")),
            "{outcome:?}"
        );
        let outcome = reload(&fx.rt, SocketPlane::Admin, &bundle_req(PERMIT_WRITE))?;
        assert!(
            matches!(&outcome, Err(DaemonError::Policy(m)) if m.contains("non-forbid")),
            "{outcome:?}"
        );
        let malformed = PolicyBundleReloadReq {
            bundle: FORBID_WRITE.to_owned(),
            bundle_sha256: "zz".to_owned(),
        };
        let outcome = reload(&fx.rt, SocketPlane::Admin, &malformed)?;
        assert!(
            matches!(outcome, Err(DaemonError::BadRequest(_))),
            "{outcome:?}"
        );

        assert!(!write_forbidden(&fx.rt)?);
        let rows = bundle_rows(&fx.state_dir)?;
        assert_eq!(rows.len(), 2, "{rows:?}");
        for row in &rows {
            assert_eq!(row["outcome"], "rejected");
            assert_eq!(row["forbid_statements"], 0);
            assert!(row["reason"].is_string());
        }
        Ok(())
    }

    #[test]
    fn valid_forbid_bundle_changes_decisions_and_persists_audit_row() -> TestResult {
        let fx = fixture("apply")?;
        assert!(!write_forbidden(&fx.rt)?);

        let resp = reload(&fx.rt, SocketPlane::Admin, &bundle_req(FORBID_WRITE))??;
        assert_eq!(resp.outcome, "applied");
        assert_eq!(resp.forbid_statements, 1);
        assert_eq!(resp.bundle_sha256, sha256_hex(FORBID_WRITE.as_bytes()));
        assert_eq!(resp.combined_overlay_bytes, FORBID_WRITE.len() as u64);
        assert!(write_forbidden(&fx.rt)?);

        let again = reload(&fx.rt, SocketPlane::Admin, &bundle_req(FORBID_WRITE))??;
        assert_eq!(again.outcome, "already_loaded");

        let rows = bundle_rows(&fx.state_dir)?;
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert_eq!(rows[0]["outcome"], "applied");
        assert_eq!(rows[0]["bundle_sha256"], resp.bundle_sha256.as_str());
        assert_eq!(rows[0]["forbid_statements"], 1);
        assert_eq!(rows[1]["outcome"], "already_loaded");
        fx.rt.verify_audit_chain()?;
        Ok(())
    }

    fn register_org(rt: &DaemonRuntime) -> Result<[SigningKey; 2], Box<dyn std::error::Error>> {
        let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
        let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
        let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
        let mut keys = BTreeMap::new();
        for (id, key) in [("k1", &k1), ("k2", &k2), ("k3", &k3)] {
            keys.insert(id.to_owned(), key.verifying_key().to_bytes());
        }
        rt.register_org_quorum_root(
            "acme",
            OrgQuorumTrustRoot {
                signer_set_epoch: 1,
                keys,
            },
        )?;
        Ok([k1, k2])
    }

    fn org_reload(
        rt: &DaemonRuntime,
        keys: &[SigningKey; 2],
        policy_epoch: u64,
        cedar: &str,
    ) -> TestResult {
        let mut env = OrgMdmEnvelopeV2 {
            schema_ver: 2,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch,
            not_after_ns: i64::MAX / 4,
            max_wall_ns: 86_400_000_000_000,
            cedar_payload: cedar.to_owned(),
            signatures: Vec::new(),
        };
        env.signatures = vec![
            sign_org_mdm_v2(&env, "k1", &keys[0]),
            sign_org_mdm_v2(&env, "k2", &keys[1]),
        ];
        rt.handle_rpc(SocketPlane::Admin, &envelope(CMD_ORG_MDM_RELOAD, &env)?)?;
        Ok(())
    }

    #[test]
    fn org_mdm_rebuild_keeps_runtime_bundle_and_audit_sink() -> TestResult {
        let fx = fixture("rebuild")?;
        let keys = register_org(&fx.rt)?;
        reload(&fx.rt, SocketPlane::Admin, &bundle_req(FORBID_WRITE))??;

        org_reload(&fx.rt, &keys, 1, FORBID_PUSH)?;
        assert!(write_forbidden(&fx.rt)?);

        // The rebuilt engine still writes audit rows and still knows the bundle.
        let again = reload(&fx.rt, SocketPlane::Admin, &bundle_req(FORBID_WRITE))??;
        assert_eq!(again.outcome, "already_loaded");
        assert_eq!(bundle_rows(&fx.state_dir)?.len(), 2);
        Ok(())
    }

    #[test]
    fn bundle_that_matches_an_org_overlay_survives_its_replacement() -> TestResult {
        let fx = fixture("overlap")?;
        let keys = register_org(&fx.rt)?;
        org_reload(&fx.rt, &keys, 1, FORBID_WRITE)?;
        let resp = reload(&fx.rt, SocketPlane::Admin, &bundle_req(FORBID_WRITE))??;
        assert_eq!(resp.outcome, "already_loaded");

        org_reload(&fx.rt, &keys, 2, FORBID_PUSH)?;
        assert!(write_forbidden(&fx.rt)?);
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn live_admin_socket_applies_bundle_and_client_socket_is_denied() -> TestResult {
        let fx = fixture("live")?;
        let rt = Arc::clone(&fx.rt);
        let client_sock = rt.client_sock.clone();
        let admin_sock = rt.admin_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let server = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));
        for _ in 0..200 {
            if client_sock.exists() && admin_sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }

        let body = serde_json::to_vec(&bundle_req(FORBID_WRITE))?;
        let (denied, applied) = tokio::task::spawn_blocking(move || {
            let call = |sock: &Path, plane| {
                LocalRpcClient::connect(sock, plane)
                    .and_then(|mut c| c.call_raw(CMD_POLICY_BUNDLE_RELOAD, body.clone()))
                    .map_err(|e| e.to_string())
            };
            (
                call(&client_sock, SocketPlane::Client),
                call(&admin_sock, SocketPlane::Admin),
            )
        })
        .await?;
        shutdown.notify_waiters();
        server.await??;

        let err = denied.err().ok_or("client plane must be denied")?;
        assert!(err.contains("unauthorized_plane"), "{err}");
        let resp: PolicyBundleReloadResp = serde_json::from_slice(&applied?)?;
        assert_eq!(resp.outcome, "applied");
        Ok(())
    }

    const BUNDLE_FILE: &str = "policy-bundles.json";

    /// A state directory that outlives one `DaemonRuntime`, so a test can restart `srxd`.
    struct Home(PathBuf);

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    impl Home {
        fn new(tag: &str) -> Result<Self, std::io::Error> {
            let base = std::env::temp_dir().join(format!("pb-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&base);
            fs::create_dir_all(base.join("state"))?;
            fs::create_dir_all(base.join("work"))?;
            Ok(Self(base))
        }

        fn bundle_file(&self) -> PathBuf {
            self.0.join("state").join(BUNDLE_FILE)
        }

        fn boot(&self) -> Result<DaemonRuntime, DaemonError> {
            DaemonRuntime::open(DaemonConfig::zero_config(
                self.0.join("state"),
                self.0.join("work"),
            ))
        }

        fn boot_with_bundle(&self, bundle: &str) -> Result<(), Box<dyn std::error::Error>> {
            let rt = self.boot()?;
            reload(&rt, SocketPlane::Admin, &bundle_req(bundle))??;
            Ok(())
        }

        /// Fails the test unless startup stops and names the state file and the way out.
        fn assert_refuses_to_start(&self, case: &str) {
            let message = match self.boot() {
                Ok(_) => String::from("srxd started"),
                Err(err) => err.to_string(),
            };
            assert!(
                message.contains(BUNDLE_FILE) && message.contains("move it away"),
                "{case}: {message}"
            );
        }
    }

    fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode))
    }

    #[test]
    fn applied_bundles_survive_a_restart() -> TestResult {
        use std::os::unix::fs::PermissionsExt;

        let home = Home::new("restart")?;
        home.boot_with_bundle(FORBID_WRITE)?;
        home.boot_with_bundle(FORBID_PUSH)?;
        assert_eq!(
            fs::metadata(home.bundle_file())?.permissions().mode() & 0o777,
            0o600
        );

        let rt = home.boot()?;
        assert!(write_forbidden(&rt)?);
        for bundle in [FORBID_WRITE, FORBID_PUSH] {
            let resp = reload(&rt, SocketPlane::Admin, &bundle_req(bundle))??;
            assert_eq!(resp.outcome, "already_loaded");
        }
        Ok(())
    }

    #[test]
    fn rejected_bundles_are_not_persisted() -> TestResult {
        let home = Home::new("norecord")?;
        let rt = home.boot()?;
        assert!(reload(&rt, SocketPlane::Admin, &bundle_req(PERMIT_WRITE))?.is_err());
        assert!(!home.bundle_file().exists());
        Ok(())
    }

    #[test]
    fn corrupt_bundle_state_stops_startup_until_an_admin_recovers() -> TestResult {
        let home = Home::new("corrupt")?;
        home.boot_with_bundle(FORBID_WRITE)?;
        let good = fs::read_to_string(home.bundle_file())?;
        let permit = serde_json::json!({
            "schema_ver": 1,
            "bundles": [{ "sha256": sha256_hex(PERMIT_WRITE.as_bytes()), "text": PERMIT_WRITE }],
        });
        let cases = [
            ("not JSON", "{".to_owned()),
            ("edited text", good.replace("WriteFile", "ReadFile")),
            (
                "unknown schema",
                good.replace("\"schema_ver\":1", "\"schema_ver\":2"),
            ),
            ("unknown field", good.replacen('{', "{\"extra\":1,", 1)),
            ("permit statement", permit.to_string()),
        ];
        for (case, content) in cases {
            assert_ne!(content, good, "{case}");
            fs::write(home.bundle_file(), content)?;
            home.assert_refuses_to_start(case);
        }

        fs::write(home.bundle_file(), &good)?;
        set_mode(&home.bundle_file(), 0o644)?;
        home.assert_refuses_to_start("group and world readable");

        let target = home.0.join("elsewhere.json");
        fs::write(&target, &good)?;
        fs::remove_file(home.bundle_file())?;
        std::os::unix::fs::symlink(&target, home.bundle_file())?;
        home.assert_refuses_to_start("symlink");

        fs::remove_file(home.bundle_file())?;
        fs::create_dir(home.bundle_file())?;
        home.assert_refuses_to_start("directory");

        // The documented recovery: move the state away, start, and apply the bundle again.
        fs::remove_dir(home.bundle_file())?;
        let rt = home.boot()?;
        assert!(!write_forbidden(&rt)?);
        reload(&rt, SocketPlane::Admin, &bundle_req(FORBID_WRITE))??;
        assert!(write_forbidden(&rt)?);
        Ok(())
    }

    #[test]
    fn a_failed_save_is_an_error_and_a_retry_persists_the_bundle() -> TestResult {
        let home = Home::new("unsaved")?;
        let rt = home.boot()?;
        fs::create_dir(home.bundle_file())?;

        let outcome = reload(&rt, SocketPlane::Admin, &bundle_req(FORBID_WRITE))?;
        assert!(
            matches!(&outcome, Err(DaemonError::Store(m)) if m.contains("not persisted")),
            "{outcome:?}"
        );
        assert!(write_forbidden(&rt)?, "the tighter policy stays active");

        fs::remove_dir(home.bundle_file())?;
        let retry = reload(&rt, SocketPlane::Admin, &bundle_req(FORBID_WRITE))??;
        assert_eq!(retry.outcome, "already_loaded");
        drop(rt);
        assert!(write_forbidden(&home.boot()?)?);
        Ok(())
    }
}
