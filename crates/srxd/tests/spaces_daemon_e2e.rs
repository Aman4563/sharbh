#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live UDS E2E tests for `v0.3` Team Spaces RPCs (`0x0DC0..=0x0DC7`, `ADR-0036`).

#[cfg(unix)]
mod unix_tests {
    use ed25519_dalek::SigningKey;
    use srx_kernel::collab::spaces::{
        DetachedEpochHeader, MemberDekStanza, SpaceDagOp, sign_space_dag_node,
    };
    use srx_proto::{
        CMD_SPACE_APPROVAL_EDIT_CONFIRM, CMD_SPACE_CREATE, CMD_SPACE_DAG_APPEND,
        CMD_SPACE_DAG_SYNC, CMD_SPACE_LIST, CMD_SPACE_MEMBER_REMOVE, CMD_SPACE_ROLE_GRANT,
        CMD_SPACE_ROTATE_EPOCH, CapFlags, LocalRpcClient, PeerRole, SocketPlane,
        SpaceApprovalEditConfirmReq, SpaceApprovalEditConfirmResp, SpaceCreateReq,
        SpaceDagAppendReq, SpaceDagAppendResp, SpaceDagSyncReq, SpaceDagSyncResp, SpaceListReq,
        SpaceListResp, SpaceMemberRemoveReq, SpaceRoleGrantReq, SpaceRotateEpochReq,
        SpaceSummaryDto, SurfaceKind,
    };
    use srxd::{DaemonConfig, DaemonRuntime, server::serve_daemon};
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::sync::Notify;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        // Keep Unix domain socket path well below macOS SUN_LEN (104 bytes).
        let dir = std::env::temp_dir().join(format!(
            "srxs-{tag}-{}-{}",
            std::process::id(),
            nanos % 1_000_000_000
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    fn call_json<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
        client: &mut LocalRpcClient,
        kind: u16,
        req: &Req,
    ) -> Result<Resp, srx_proto::ProtoError> {
        let body = serde_json::to_vec(req).unwrap_or_else(|e| panic!("enc req: {e}"));
        let raw = client.call_raw(kind, body)?;
        Ok(serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec resp: {e}")))
    }

    #[tokio::test]
    async fn live_uds_spaces_lifecycle_cas_and_policy_walls() {
        let state_dir = temp_dir("st");
        let work_dir = temp_dir("wk");
        let rt = Arc::new(
            DaemonRuntime::open(DaemonConfig::zero_config(
                state_dir.clone(),
                work_dir.clone(),
            ))
            .unwrap_or_else(|e| panic!("open runtime: {e}")),
        );
        let client_sock = rt.client_sock.clone();
        let worker_sock = rt.worker_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));

        for _ in 0..80 {
            if client_sock.exists() && worker_sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(client_sock.exists());

        let cs = client_sock.clone();
        let _ = worker_sock;
        tokio::task::spawn_blocking(move || {
            let mut client = LocalRpcClient::connect_with_caps(
                &cs,
                SocketPlane::Client,
                CapFlags::TEAM_SPACES_V1.bits(),
            )
            .unwrap_or_else(|e| panic!("connect client: {e}"));
            assert_ne!(
                client.negotiated_caps() & CapFlags::TEAM_SPACES_V1.bits(),
                0,
                "TEAM_SPACES_V1 must negotiate with srxd"
            );

            let admin_a = SigningKey::from_bytes(&[0x11; 32]);
            let admin_b = SigningKey::from_bytes(&[0x22; 32]);
            let pk_a = admin_a.verifying_key().to_bytes();
            let pk_b = admin_b.verifying_key().to_bytes();

            let hdr1 = DetachedEpochHeader {
                space_id: "alpha".to_owned(),
                epoch: 1,
                dek_commitment_sha256: [0xA1; 32],
                stanzas: vec![MemberDekStanza {
                    member_pk: pk_a,
                    envelope_ver: 1,
                    stanza_bytes: vec![0x55; 32],
                }],
            };
            let hdr1_sha = hdr1
                .header_sha256()
                .unwrap_or_else(|e| panic!("hdr1 sha: {e}"));
            let genesis = sign_space_dag_node(
                "alpha",
                vec![],
                &admin_a,
                SpaceDagOp::Genesis {
                    space_id: "alpha".to_owned(),
                    epoch: 1,
                    epoch_header_sha256: hdr1_sha,
                    dek_commitment_sha256: [0xA1; 32],
                },
                100,
            )
            .unwrap_or_else(|e| panic!("genesis: {e}"));

            let created: SpaceSummaryDto = call_json(
                &mut client,
                CMD_SPACE_CREATE,
                &SpaceCreateReq {
                    space_id: "alpha".to_owned(),
                    genesis_node_json: serde_json::to_string(&genesis)
                        .unwrap_or_else(|e| panic!("json: {e}")),
                    epoch_header_json: Some(
                        serde_json::to_string(&hdr1).unwrap_or_else(|e| panic!("json: {e}")),
                    ),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            )
            .unwrap_or_else(|e| panic!("create: {e}"));
            assert_eq!(created.current_epoch, 1);
            assert_eq!(created.member_count, 1);

            let listed: SpaceListResp = call_json(
                &mut client,
                CMD_SPACE_LIST,
                &SpaceListReq { limit: Some(10) },
            )
            .unwrap_or_else(|e| panic!("list: {e}"));
            assert_eq!(listed.spaces.len(), 1);
            assert_eq!(listed.spaces[0].space_id, "alpha");

            // Observer mutation denied by inv-18a.
            let add_b = sign_space_dag_node(
                "alpha",
                vec![genesis.node_hash],
                &admin_a,
                SpaceDagOp::AddMember {
                    member_pk: pk_b,
                    role: PeerRole::Collaborator,
                    epoch: 1,
                    epoch_header_sha256: hdr1_sha,
                },
                200,
            )
            .unwrap_or_else(|e| panic!("add_b: {e}"));
            let obs_err = call_json::<_, SpaceDagAppendResp>(
                &mut client,
                CMD_SPACE_DAG_APPEND,
                &SpaceDagAppendReq {
                    space_id: "alpha".to_owned(),
                    node_json: serde_json::to_string(&add_b)
                        .unwrap_or_else(|e| panic!("json: {e}")),
                    epoch_header_json: None,
                    actor_role: Some("Observer".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            );
            assert!(
                obs_err
                    .err()
                    .is_some_and(|e| e.to_string().contains("inv-18a-space-role-guard"))
            );

            // Operator appends AddMember(B).
            let app_resp: SpaceDagAppendResp = call_json(
                &mut client,
                CMD_SPACE_DAG_APPEND,
                &SpaceDagAppendReq {
                    space_id: "alpha".to_owned(),
                    node_json: serde_json::to_string(&add_b)
                        .unwrap_or_else(|e| panic!("json: {e}")),
                    epoch_header_json: None,
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            )
            .unwrap_or_else(|e| panic!("append add_b: {e}"));
            assert_eq!(app_resp.summary.member_count, 2);

            // GrantRole promotes B to Operator.
            let grant_b = sign_space_dag_node(
                "alpha",
                vec![add_b.node_hash],
                &admin_a,
                SpaceDagOp::GrantRole {
                    member_pk: pk_b,
                    role: PeerRole::Operator,
                },
                300,
            )
            .unwrap_or_else(|e| panic!("grant_b: {e}"));
            let grant_resp: SpaceDagAppendResp = call_json(
                &mut client,
                CMD_SPACE_ROLE_GRANT,
                &SpaceRoleGrantReq {
                    space_id: "alpha".to_owned(),
                    node_json: serde_json::to_string(&grant_b)
                        .unwrap_or_else(|e| panic!("json: {e}")),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            )
            .unwrap_or_else(|e| panic!("role_grant: {e}"));
            assert_eq!(grant_resp.summary.member_count, 2);

            // RotateEpoch advances to epoch 2.
            let hdr2 = DetachedEpochHeader {
                space_id: "alpha".to_owned(),
                epoch: 2,
                dek_commitment_sha256: [0xA2; 32],
                stanzas: vec![
                    MemberDekStanza {
                        member_pk: pk_a,
                        envelope_ver: 1,
                        stanza_bytes: vec![0x66; 32],
                    },
                    MemberDekStanza {
                        member_pk: pk_b,
                        envelope_ver: 1,
                        stanza_bytes: vec![0x77; 32],
                    },
                ],
            };
            let hdr2_sha = hdr2
                .header_sha256()
                .unwrap_or_else(|e| panic!("hdr2 sha: {e}"));
            let rot2 = sign_space_dag_node(
                "alpha",
                vec![grant_b.node_hash],
                &admin_a,
                SpaceDagOp::RotateEpoch {
                    new_epoch: 2,
                    epoch_header_sha256: hdr2_sha,
                    dek_commitment_sha256: [0xA2; 32],
                },
                400,
            )
            .unwrap_or_else(|e| panic!("rot2: {e}"));
            let rot_resp: SpaceDagAppendResp = call_json(
                &mut client,
                CMD_SPACE_ROTATE_EPOCH,
                &SpaceRotateEpochReq {
                    space_id: "alpha".to_owned(),
                    node_json: serde_json::to_string(&rot2).unwrap_or_else(|e| panic!("json: {e}")),
                    epoch_header_json: Some(
                        serde_json::to_string(&hdr2).unwrap_or_else(|e| panic!("json: {e}")),
                    ),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            )
            .unwrap_or_else(|e| panic!("rotate_epoch: {e}"));
            assert_eq!(rot_resp.summary.current_epoch, 2);

            // RemoveMemberAndRotate removes B and advances to epoch 3 with fresh DEK.
            let hdr3 = DetachedEpochHeader {
                space_id: "alpha".to_owned(),
                epoch: 3,
                dek_commitment_sha256: [0xA3; 32],
                stanzas: vec![MemberDekStanza {
                    member_pk: pk_a,
                    envelope_ver: 1,
                    stanza_bytes: vec![0x88; 32],
                }],
            };
            let hdr3_sha = hdr3
                .header_sha256()
                .unwrap_or_else(|e| panic!("hdr3 sha: {e}"));
            let rm_b = sign_space_dag_node(
                "alpha",
                vec![rot2.node_hash],
                &admin_a,
                SpaceDagOp::RemoveMemberAndRotate {
                    removed_pk: pk_b,
                    new_epoch: 3,
                    epoch_header_sha256: hdr3_sha,
                    new_dek_commitment_sha256: [0xA3; 32],
                },
                500,
            )
            .unwrap_or_else(|e| panic!("rm_b: {e}"));
            let rm_resp: SpaceDagAppendResp = call_json(
                &mut client,
                CMD_SPACE_MEMBER_REMOVE,
                &SpaceMemberRemoveReq {
                    space_id: "alpha".to_owned(),
                    node_json: serde_json::to_string(&rm_b).unwrap_or_else(|e| panic!("json: {e}")),
                    epoch_header_json: Some(
                        serde_json::to_string(&hdr3).unwrap_or_else(|e| panic!("json: {e}")),
                    ),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            )
            .unwrap_or_else(|e| panic!("member_remove: {e}"));
            assert_eq!(rm_resp.summary.current_epoch, 3);
            assert_eq!(rm_resp.summary.member_count, 1);
            assert_eq!(rm_resp.summary.revoked_count, 1);

            // LastAdminProtected: removing sole admin A fails closed.
            let rm_a = sign_space_dag_node(
                "alpha",
                vec![rm_b.node_hash],
                &admin_a,
                SpaceDagOp::RemoveMemberAndRotate {
                    removed_pk: pk_a,
                    new_epoch: 4,
                    epoch_header_sha256: [0x44; 32],
                    new_dek_commitment_sha256: [0xA4; 32],
                },
                600,
            )
            .unwrap_or_else(|e| panic!("rm_a: {e}"));
            let last_err = call_json::<_, SpaceDagAppendResp>(
                &mut client,
                CMD_SPACE_MEMBER_REMOVE,
                &SpaceMemberRemoveReq {
                    space_id: "alpha".to_owned(),
                    node_json: serde_json::to_string(&rm_a).unwrap_or_else(|e| panic!("json: {e}")),
                    epoch_header_json: None,
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            );
            assert!(
                last_err
                    .err()
                    .is_some_and(|e| e.to_string().contains("LastAdminProtected"))
            );

            // DAG sync returns all 5 nodes when known list is empty, and denies TvKiosk (inv-18b).
            let synced: SpaceDagSyncResp = call_json(
                &mut client,
                CMD_SPACE_DAG_SYNC,
                &SpaceDagSyncReq {
                    space_id: "alpha".to_owned(),
                    known_node_hashes_hex: vec![],
                    actor_role: Some("Observer".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("sync: {e}"));
            assert_eq!(synced.missing_nodes_json.len(), 5);
            assert_eq!(synced.current_epoch, 3);
            assert!(synced.current_epoch_header_json.is_some());

            let tv_err = call_json::<_, SpaceDagSyncResp>(
                &mut client,
                CMD_SPACE_DAG_SYNC,
                &SpaceDagSyncReq {
                    space_id: "alpha".to_owned(),
                    known_node_hashes_hex: vec![],
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::TvKiosk),
                },
            );
            assert!(
                tv_err
                    .err()
                    .is_some_and(|e| e.to_string().contains("inv-18b-space-kiosk-deny"))
            );

            // Approval edit confirm CAS: first wins with audit_seq, replay returns accepted=false.
            let confirm_req = SpaceApprovalEditConfirmReq {
                space_id: "alpha".to_owned(),
                request_id_hex: "aa".repeat(16),
                action_digest_hex: "bb".repeat(32),
                edited_patch_sha256_hex: "cc".repeat(32),
                actor: "operator".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::Cli),
            };
            let first: SpaceApprovalEditConfirmResp =
                call_json(&mut client, CMD_SPACE_APPROVAL_EDIT_CONFIRM, &confirm_req)
                    .unwrap_or_else(|e| panic!("confirm 1: {e}"));
            assert!(first.accepted);
            assert!(first.audit_seq.is_some());

            let second: SpaceApprovalEditConfirmResp =
                call_json(&mut client, CMD_SPACE_APPROVAL_EDIT_CONFIRM, &confirm_req)
                    .unwrap_or_else(|e| panic!("confirm 2: {e}"));
            assert!(!second.accepted);
            assert!(second.audit_seq.is_none());
        })
        .await
        .unwrap_or_else(|e| panic!("blocking join: {e}"));

        // Worker plane must be rejected for all Space RPCs.
        for op in [
            CMD_SPACE_CREATE,
            CMD_SPACE_LIST,
            CMD_SPACE_DAG_APPEND,
            CMD_SPACE_DAG_SYNC,
            CMD_SPACE_ROTATE_EPOCH,
            CMD_SPACE_ROLE_GRANT,
            CMD_SPACE_MEMBER_REMOVE,
            CMD_SPACE_APPROVAL_EDIT_CONFIRM,
        ] {
            let env = srx_proto::RpcEnvelope {
                proto_version: srx_proto::ProtoVersion::CURRENT,
                kind: op,
                body_bytes: b"{}".to_vec(),
                ext_bytes: Vec::new(),
            };
            assert!(
                matches!(
                    rt.handle_rpc(SocketPlane::Worker, &env),
                    Err(srxd::DaemonError::UnauthorizedPlane(got)) if got == op
                ),
                "worker plane must be denied opcode {op:#06x}"
            );
        }

        shutdown.notify_waiters();
        let _ = tokio::time::timeout(Duration::from_secs(5), server_task).await;
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
