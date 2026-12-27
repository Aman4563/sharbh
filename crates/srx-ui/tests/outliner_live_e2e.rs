#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` + `srx-index` E2E tests for `srx-ui` outliner opcodes (`0x0818..=0x081F`).

#[cfg(unix)]
mod unix_ui_outliner_live_e2e {
    use srx_icons::theme::ThemeId;
    use srx_kit::{
        PdfAnnotKind, PdfAnnotation, PdfAnnotationSidecar, SurfaceError, WhiteboardDocument,
        WhiteboardShape, WhiteboardShapeKind, render_pdf_annot_yaml, render_whiteboard_yaml,
    };
    use srx_proto::{
        DatalogResultPreset, GraphDatalogQueryReq, GraphForceLayoutReq, OutlinerPatchFileReq,
        OutlinerPatchOp, PdfAnnotationListReq, PdfAnnotationUpsertReq, SrsDueListReq, SrsRating,
        SrsRecordReviewReq, WhiteboardLoadReq, WhiteboardPatchReq,
    };
    use srx_ui::{
        DesktopLiveAction, DesktopLiveResult, DesktopShell, GpuBackend, HeadlessDesktopBackend,
    };
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const FAKE_GH_SECRET: &str = "ghp_1234567890abcdef1234567890abcdef1234";

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    struct TempDirGuard(PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn temp_dir(tag: &str) -> TempDirGuard {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            % 1_000_000_000;
        let dir = std::env::temp_dir().join(format!("srx-u9-{tag}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        TempDirGuard(dir)
    }

    fn find_bin(name: &str) -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        for ancestor in exe.ancestors() {
            let candidate = ancestor.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }

    fn seed_vault(root: &Path) {
        fs::create_dir_all(root.join(".srx")).unwrap_or_else(|e| panic!("mkdir .srx: {e}"));
        fs::create_dir_all(root.join("journals")).unwrap_or_else(|e| panic!("mkdir journals: {e}"));
        fs::create_dir_all(root.join("pages")).unwrap_or_else(|e| panic!("mkdir pages: {e}"));
        fs::write(root.join(".srx/vault.toml"), "version = 1\n")
            .unwrap_or_else(|e| panic!("write vault.toml: {e}"));
        fs::write(
            root.join("journals/2026_12_27.md"),
            "- TODO Ship Wave 9 #card\n  - See [[arch]]\n",
        )
        .unwrap_or_else(|e| panic!("write journal: {e}"));
        fs::write(
            root.join("pages/arch.md"),
            "- Architecture overview\n  - Back to [[2026_12_27]]\n",
        )
        .unwrap_or_else(|e| panic!("write arch.md: {e}"));
    }

    #[test]
    fn live_srxd_outliner_v040_ui_roundtrip_and_kiosk_guards() {
        let Some(srxd_bin) = find_bin("srxd") else {
            panic!(
                "missing srxd binary; run `cargo build -p srxd --no-default-features -p srx-index`"
            );
        };
        let state = temp_dir("state");
        let vault = temp_dir("vault");
        seed_vault(&vault.0);
        let vault_root = vault.0.to_string_lossy().into_owned();

        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args([
                    "--state-dir",
                    &state.0.to_string_lossy(),
                    "--workspace",
                    &vault_root,
                ])
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );
        let sock = state.0.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while !sock.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        assert!(sock.exists(), "srxd client.sock did not appear");

        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::new(
                1280,
                720,
                GpuBackend::VulkanLavapipe,
            )),
            false,
            ThemeId::SharbhDark,
        );
        shell.attach_daemon(state.0.clone());

        // 1. Whiteboard load -> patch -> conflict -> secret block -> reload (`0x081C..=0x081D`).
        let empty_wb =
            match shell.dispatch_live_action(DesktopLiveAction::WhiteboardLoad(WhiteboardLoadReq {
                vault_root: vault_root.clone(),
                slug: "arch".to_owned(),
            })) {
                Ok(DesktopLiveResult::WhiteboardLoad(r)) => r,
                other => panic!("unexpected whiteboard load: {other:?}"),
            };
        assert!(!empty_wb.exists);

        let wb_doc = WhiteboardDocument {
            version: 1,
            title: "Wave9 Board".to_owned(),
            shapes: vec![WhiteboardShape {
                id: "s1".to_owned(),
                kind: WhiteboardShapeKind::Rect,
                x_bp: 500,
                y_bp: 500,
                w_bp: 1600,
                h_bp: 900,
                label: "Wave9Node".to_owned(),
                target: "arch".to_owned(),
                from_id: None,
                to_id: None,
                color: None,
            }],
        };
        let wb_yaml =
            render_whiteboard_yaml(&wb_doc).unwrap_or_else(|e| panic!("render wb yaml: {e}"));
        let patched = match shell.dispatch_live_action(DesktopLiveAction::WhiteboardPatch(
            WhiteboardPatchReq {
                vault_root: vault_root.clone(),
                slug: "arch".to_owned(),
                expected_blake3: empty_wb.blake3,
                yaml_body: wb_yaml.clone(),
            },
        )) {
            Ok(DesktopLiveResult::WhiteboardPatch(r)) => r,
            other => panic!("unexpected whiteboard patch: {other:?}"),
        };
        assert!(!patched.conflict);
        assert!(!patched.secret_blocked);
        assert_eq!(patched.shape_count, 1);

        let conflict = match shell.dispatch_live_action(DesktopLiveAction::WhiteboardPatch(
            WhiteboardPatchReq {
                vault_root: vault_root.clone(),
                slug: "arch".to_owned(),
                expected_blake3: empty_wb.blake3,
                yaml_body: wb_yaml,
            },
        )) {
            Ok(DesktopLiveResult::WhiteboardPatch(r)) => r,
            other => panic!("unexpected whiteboard conflict: {other:?}"),
        };
        assert!(conflict.conflict);

        let secret_wb = WhiteboardDocument {
            version: 1,
            title: "Secret".to_owned(),
            shapes: vec![WhiteboardShape {
                id: "s1".to_owned(),
                kind: WhiteboardShapeKind::Text,
                x_bp: 100,
                y_bp: 100,
                w_bp: 500,
                h_bp: 500,
                label: FAKE_GH_SECRET.to_owned(),
                target: String::new(),
                from_id: None,
                to_id: None,
                color: None,
            }],
        };
        let secret_wb_yaml =
            render_whiteboard_yaml(&secret_wb).unwrap_or_else(|e| panic!("secret wb yaml: {e}"));
        let blocked = match shell.dispatch_live_action(DesktopLiveAction::WhiteboardPatch(
            WhiteboardPatchReq {
                vault_root: vault_root.clone(),
                slug: "arch".to_owned(),
                expected_blake3: patched.new_blake3,
                yaml_body: secret_wb_yaml,
            },
        )) {
            Ok(DesktopLiveResult::WhiteboardPatch(r)) => r,
            other => panic!("unexpected secret block: {other:?}"),
        };
        assert!(blocked.secret_blocked);

        let loaded_wb =
            match shell.dispatch_live_action(DesktopLiveAction::WhiteboardLoad(WhiteboardLoadReq {
                vault_root: vault_root.clone(),
                slug: "arch".to_owned(),
            })) {
                Ok(DesktopLiveResult::WhiteboardLoad(r)) => r,
                other => panic!("unexpected wb reload: {other:?}"),
            };
        assert!(loaded_wb.exists);
        assert_eq!(loaded_wb.blake3, patched.new_blake3);

        // 2. PDF annotation list -> upsert -> secret block -> reload (`0x081E..=0x081F`).
        let empty_pdf = match shell.dispatch_live_action(DesktopLiveAction::PdfAnnotationList(
            PdfAnnotationListReq {
                vault_root: vault_root.clone(),
                pdf_stem: "paper".to_owned(),
            },
        )) {
            Ok(DesktopLiveResult::PdfAnnotationList(r)) => r,
            other => panic!("unexpected pdf list: {other:?}"),
        };
        assert!(!empty_pdf.exists);

        let pdf_doc = PdfAnnotationSidecar {
            version: 1,
            pdf_stem: "paper".to_owned(),
            annotations: vec![PdfAnnotation {
                id: "a1".to_owned(),
                page: 1,
                kind: PdfAnnotKind::Highlight,
                x_bp: 1000,
                y_bp: 1000,
                w_bp: 3000,
                h_bp: 500,
                color: "#f5c542".to_owned(),
                note_redacted: "Wave9Lemma".to_owned(),
                quote_redacted: None,
                block_uuid: None,
            }],
        };
        let pdf_yaml =
            render_pdf_annot_yaml(&pdf_doc).unwrap_or_else(|e| panic!("render pdf yaml: {e}"));
        let pdf_up = match shell.dispatch_live_action(DesktopLiveAction::PdfAnnotationUpsert(
            PdfAnnotationUpsertReq {
                vault_root: vault_root.clone(),
                pdf_stem: "paper".to_owned(),
                expected_blake3: empty_pdf.blake3,
                yaml_body: pdf_yaml,
            },
        )) {
            Ok(DesktopLiveResult::PdfAnnotationUpsert(r)) => r,
            other => panic!("unexpected pdf upsert: {other:?}"),
        };
        assert!(!pdf_up.conflict);
        assert!(!pdf_up.secret_blocked);
        assert_eq!(pdf_up.annotation_count, 1);

        let secret_pdf = PdfAnnotationSidecar {
            version: 1,
            pdf_stem: "paper".to_owned(),
            annotations: vec![PdfAnnotation {
                id: "a1".to_owned(),
                page: 1,
                kind: PdfAnnotKind::StickyNote,
                x_bp: 1000,
                y_bp: 1000,
                w_bp: 2000,
                h_bp: 500,
                color: "#4aa3ff".to_owned(),
                note_redacted: FAKE_GH_SECRET.to_owned(),
                quote_redacted: None,
                block_uuid: None,
            }],
        };
        let secret_pdf_yaml =
            render_pdf_annot_yaml(&secret_pdf).unwrap_or_else(|e| panic!("secret pdf yaml: {e}"));
        let pdf_blocked = match shell.dispatch_live_action(DesktopLiveAction::PdfAnnotationUpsert(
            PdfAnnotationUpsertReq {
                vault_root: vault_root.clone(),
                pdf_stem: "paper".to_owned(),
                expected_blake3: pdf_up.new_blake3,
                yaml_body: secret_pdf_yaml,
            },
        )) {
            Ok(DesktopLiveResult::PdfAnnotationUpsert(r)) => r,
            other => panic!("unexpected pdf secret block: {other:?}"),
        };
        assert!(pdf_blocked.secret_blocked);

        let loaded_pdf = match shell.dispatch_live_action(DesktopLiveAction::PdfAnnotationList(
            PdfAnnotationListReq {
                vault_root: vault_root.clone(),
                pdf_stem: "paper".to_owned(),
            },
        )) {
            Ok(DesktopLiveResult::PdfAnnotationList(r)) => r,
            other => panic!("unexpected pdf reload: {other:?}"),
        };
        assert!(loaded_pdf.exists);
        assert_eq!(loaded_pdf.blake3, pdf_up.new_blake3);

        // 3. Datalog query (`0x0818`), SRS due/review (`0x0819..=0x081A`), Force Graph (`0x081B`).
        let datalog = match shell.dispatch_live_action(DesktopLiveAction::GraphDatalogQuery(
            GraphDatalogQueryReq {
                vault_root: vault_root.clone(),
                query_expr:
                    "#+BEGIN_QUERY {:query [:find ?b :where [?b :block/marker \"TODO\"]]} #+END_QUERY"
                        .to_owned(),
                preset: Some(DatalogResultPreset::Compact),
                limit: 20,
                cursor: None,
            },
        )) {
            Ok(DesktopLiveResult::GraphDatalogQuery(r)) => r,
            other => panic!("unexpected datalog response: {other:?}"),
        };
        assert!(
            datalog
                .rows
                .iter()
                .any(|row| row.body_redacted.contains("Ship Wave 9")),
            "expected Ship Wave 9 in datalog rows: {:?}",
            datalog.rows
        );

        let due = match shell.dispatch_live_action(DesktopLiveAction::SrsDueList(SrsDueListReq {
            vault_root: vault_root.clone(),
            now_epoch_s: 2_000_000_000,
            limit: 20,
            cursor: None,
        })) {
            Ok(DesktopLiveResult::SrsDueList(r)) => r,
            other => panic!("unexpected srs due response: {other:?}"),
        };
        assert!(!due.cards.is_empty(), "expected at least 1 due #card");

        let reviewed = match shell.dispatch_live_action(DesktopLiveAction::SrsRecordReview(
            SrsRecordReviewReq {
                vault_root: vault_root.clone(),
                block_id: due.cards[0].block_id,
                rating: SrsRating::Good,
                now_epoch_s: 2_000_000_000,
            },
        )) {
            Ok(DesktopLiveResult::SrsRecordReview(r)) => r,
            other => panic!("unexpected srs review response: {other:?}"),
        };
        assert!(reviewed.card.repetitions >= 1);
        assert!(reviewed.card.interval_days >= 1);

        let layout = match shell.dispatch_live_action(DesktopLiveAction::GraphForceLayout(
            GraphForceLayoutReq {
                vault_root: vault_root.clone(),
                max_nodes: 64,
                max_edges: 128,
                iterations: 20,
            },
        )) {
            Ok(DesktopLiveResult::GraphForceLayout(r)) => r,
            other => panic!("unexpected force layout response: {other:?}"),
        };
        assert!(layout.nodes.len() >= 2, "nodes={}", layout.nodes.len());
        assert!(!layout.edges.is_empty(), "edges={}", layout.edges.len());

        // 4. TV kiosk blocks mutating outliner actions before hitting the socket.
        let mut kiosk = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::new(
                1920,
                1080,
                GpuBackend::VulkanLavapipe,
            )),
            true,
            ThemeId::SharbhDark,
        );
        kiosk.attach_daemon(state.0.clone());
        assert_eq!(
            kiosk.dispatch_live_action(DesktopLiveAction::SrsRecordReview(SrsRecordReviewReq {
                vault_root: vault_root.clone(),
                block_id: due.cards[0].block_id,
                rating: SrsRating::Again,
                now_epoch_s: 2_000_000_000,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.dispatch_live_action(DesktopLiveAction::WhiteboardPatch(WhiteboardPatchReq {
                vault_root: vault_root.clone(),
                slug: "arch".to_owned(),
                expected_blake3: patched.new_blake3,
                yaml_body: "version: 1\ntitle: t\nshapes: []\n".to_owned(),
            })),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.dispatch_live_action(DesktopLiveAction::PdfAnnotationUpsert(
                PdfAnnotationUpsertReq {
                    vault_root: vault_root.clone(),
                    pdf_stem: "paper".to_owned(),
                    expected_blake3: pdf_up.new_blake3,
                    yaml_body: "version: 1\npdf_stem: paper\nannotations: []\n".to_owned(),
                }
            )),
            Err(SurfaceError::TvKioskReadOnly)
        );

        // 5. Real OutlinerPatchFile CAS roundtrip: edit -> verify disk -> stale conflict -> secret block.
        let journal_rel = "journals/2026_12_27.md";
        let orig_bytes =
            fs::read(vault.0.join(journal_rel)).unwrap_or_else(|e| panic!("read journal: {e}"));
        let orig_hash = *blake3::hash(&orig_bytes).as_bytes();
        let edited_text = "- TODO Ship Wave 13 #card\n  - See [[arch]]\n";
        let patch_ok = match shell.dispatch_live_action(DesktopLiveAction::OutlinerPatchFile(
            OutlinerPatchFileReq {
                vault_root: vault_root.clone(),
                rel_path: journal_rel.to_owned(),
                expected_blake3: orig_hash,
                edits: vec![OutlinerPatchOp {
                    start_byte: 0,
                    end_byte: orig_bytes.len() as u64,
                    replacement: edited_text.to_owned(),
                }],
            },
        )) {
            Ok(DesktopLiveResult::OutlinerPatchFile(r)) => r,
            other => panic!("unexpected outliner patch: {other:?}"),
        };
        assert!(!patch_ok.conflict);
        assert!(patch_ok.diagnostic.is_none());
        let disk_after = fs::read_to_string(vault.0.join(journal_rel))
            .unwrap_or_else(|e| panic!("read edited journal: {e}"));
        assert_eq!(disk_after, edited_text);

        let patch_conflict = match shell.dispatch_live_action(DesktopLiveAction::OutlinerPatchFile(
            OutlinerPatchFileReq {
                vault_root: vault_root.clone(),
                rel_path: journal_rel.to_owned(),
                expected_blake3: orig_hash,
                edits: vec![OutlinerPatchOp {
                    start_byte: 0,
                    end_byte: edited_text.len() as u64,
                    replacement: "- stale\n".to_owned(),
                }],
            },
        )) {
            Ok(DesktopLiveResult::OutlinerPatchFile(r)) => r,
            other => panic!("unexpected conflict patch: {other:?}"),
        };
        assert!(patch_conflict.conflict);

        let patch_secret = match shell.dispatch_live_action(DesktopLiveAction::OutlinerPatchFile(
            OutlinerPatchFileReq {
                vault_root,
                rel_path: journal_rel.to_owned(),
                expected_blake3: patch_ok.new_blake3,
                edits: vec![OutlinerPatchOp {
                    start_byte: 0,
                    end_byte: edited_text.len() as u64,
                    replacement: format!("- secret {FAKE_GH_SECRET}\n"),
                }],
            },
        )) {
            Ok(DesktopLiveResult::OutlinerPatchFile(r)) => r,
            other => panic!("unexpected secret patch: {other:?}"),
        };
        assert!(
            patch_secret
                .diagnostic
                .as_deref()
                .is_some_and(|d| d.contains("secret"))
        );
        assert_eq!(
            fs::read_to_string(vault.0.join(journal_rel))
                .unwrap_or_else(|e| panic!("re-read journal: {e}")),
            edited_text
        );
    }
}
