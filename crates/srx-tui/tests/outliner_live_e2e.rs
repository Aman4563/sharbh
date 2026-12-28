#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` + `srx-index` E2E tests for `srx-tui` outliner slash commands and SRS rating keys.

#[cfg(unix)]
mod unix_tui_outliner_live_e2e {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use srx_kernel::PathRedactionContext;
    use srx_kit::{
        PdfAnnotKind, PdfAnnotation, PdfAnnotationSidecar, WhiteboardDocument, WhiteboardShape,
        WhiteboardShapeKind, render_pdf_annot_yaml, render_whiteboard_yaml,
    };
    use srx_proto::{
        PdfAnnotationListReq, PdfAnnotationUpsertReq, WhiteboardLoadReq, WhiteboardPatchReq,
    };
    use srx_tui::{DaemonBridge, TuiApp, dispatch_submitted_line, handle_key_event};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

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
        let dir = std::env::temp_dir().join(format!("srx-t9-{tag}-{nanos}"));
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
    fn live_srxd_tui_outliner_slash_commands_and_srs_rating() {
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

        let bridge = DaemonBridge::new(state.0.clone());
        let ctx = PathRedactionContext::default();
        let mut app = TuiApp::new();

        // Seed whiteboard via live IPC and read via /whiteboard.
        let empty_wb = bridge
            .whiteboard_load(&WhiteboardLoadReq {
                vault_root: vault_root.clone(),
                slug: "arch".to_owned(),
            })
            .unwrap_or_else(|e| panic!("wb load: {e}"));
        let wb_yaml = render_whiteboard_yaml(&WhiteboardDocument {
            version: 1,
            title: "Wave9".to_owned(),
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
        })
        .unwrap_or_else(|e| panic!("wb yaml: {e}"));
        let wb_patch = bridge
            .whiteboard_patch(&WhiteboardPatchReq {
                vault_root: vault_root.clone(),
                slug: "arch".to_owned(),
                expected_blake3: empty_wb.blake3,
                yaml_body: wb_yaml,
            })
            .unwrap_or_else(|e| panic!("wb patch: {e}"));
        assert!(!wb_patch.conflict && !wb_patch.secret_blocked);

        let _ = dispatch_submitted_line(
            &mut app,
            "/whiteboard arch",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[whiteboard]") && l.contains("exists=true shapes=1")),
            "chat_lines={:?}",
            app.chat_lines
        );

        // Seed PDF sidecar via live IPC and read via /pdf-notes.
        let empty_pdf = bridge
            .pdf_annotation_list(&PdfAnnotationListReq {
                vault_root: vault_root.clone(),
                pdf_stem: "paper".to_owned(),
            })
            .unwrap_or_else(|e| panic!("pdf list: {e}"));
        let pdf_yaml = render_pdf_annot_yaml(&PdfAnnotationSidecar {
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
        })
        .unwrap_or_else(|e| panic!("pdf yaml: {e}"));
        let pdf_up = bridge
            .pdf_annotation_upsert(&PdfAnnotationUpsertReq {
                vault_root: vault_root.clone(),
                pdf_stem: "paper".to_owned(),
                expected_blake3: empty_pdf.blake3,
                yaml_body: pdf_yaml,
            })
            .unwrap_or_else(|e| panic!("pdf upsert: {e}"));
        assert!(!pdf_up.conflict && !pdf_up.secret_blocked);

        let _ = dispatch_submitted_line(
            &mut app,
            "/pdf-notes paper",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[pdf-notes]") && l.contains("exists=true annotations=1")),
            "chat_lines={:?}",
            app.chat_lines
        );

        // /datalog executes live query against srxd + srx-index.
        let _ = dispatch_submitted_line(
            &mut app,
            "/datalog #+BEGIN_QUERY {:query [:find ?b :where [?b :block/marker \"TODO\"]]} #+END_QUERY",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[datalog] rows=1")),
            "chat_lines={:?}",
            app.chat_lines
        );
        assert_eq!(app.outliner.last_query_rows.len(), 1);
        assert!(
            app.chat_lines.iter().any(|l| l.contains("Ship Wave 9")),
            "chat_lines={:?}",
            app.chat_lines
        );

        // /graph populates force layout nodes and edges.
        let _ = dispatch_submitted_line(&mut app, "/graph", &ctx, Some(&vault.0), Some(&bridge));
        let layout = app
            .outliner
            .graph_layout
            .as_ref()
            .unwrap_or_else(|| panic!("expected graph_layout to be populated"));
        assert!(layout.nodes.len() >= 2);
        assert!(!layout.edges.is_empty());

        // /srs loads due #card and pressing '3' records a Good review via live IPC.
        let _ = dispatch_submitted_line(&mut app, "/srs", &ctx, Some(&vault.0), Some(&bridge));
        assert!(!app.outliner.srs_cards.is_empty(), "expected due #card");
        let _ = handle_key_event(
            &mut app,
            KeyEvent::new(KeyCode::Char('3'), KeyModifiers::NONE),
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(
            app.outliner
                .status_banner
                .as_deref()
                .is_some_and(|s| s.contains("Reviewed")),
            "status_banner={:?}",
            app.outliner.status_banner
        );
        assert!(app.outliner.srs_cards[0].repetitions >= 1);

        // /srs Space flips the selected card answer.
        if let Some(c) = app
            .outliner
            .srs_cards
            .get_mut(app.outliner.selected_srs_idx)
        {
            c.answer_redacted = "Wave9Answer".to_owned();
        }
        assert!(!app.outliner.srs_answer_revealed);
        let _ = handle_key_event(
            &mut app,
            KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(app.outliner.srs_answer_revealed);

        // Seed today's journal and verify /journal loads real disk file + context.
        let today_rel = srx_tui::TuiOutlinerState::today_journal_rel_path(Some(&vault.0));
        let today_abs = vault.0.join(&today_rel);
        if let Some(parent) = today_abs.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir today parent: {e}"));
        }
        fs::write(&today_abs, "- Today entry [[arch]]\n")
            .unwrap_or_else(|e| panic!("write today journal: {e}"));
        let _ = bridge
            .graph_reindex_path(&srx_proto::GraphReindexPathReq {
                vault_root: vault_root.clone(),
                rel_path: today_rel.clone(),
                expected_blake3: srx_editor::compute_streamed_blake3(
                    &srx_editor::RopeBuffer::from_str("- Today entry [[arch]]\n"),
                ),
            })
            .unwrap_or_else(|e| panic!("reindex today: {e}"));

        app.outliner.active = false;
        let _ = dispatch_submitted_line(&mut app, "/journal", &ctx, Some(&vault.0), Some(&bridge));
        assert!(app.outliner.active);
        assert_eq!(app.outliner.active_rel_path, today_rel);
        assert!(app.outliner.source_text.contains("Today entry"));
        assert!(app.outliner.neighbors.is_some());

        // Inline edit (i -> type -> Esc) saves via CAS OutlinerPatchFile to disk.
        let _ = handle_key_event(
            &mut app,
            KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE),
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        for ch in [' ', 'O', 'K'] {
            let _ = handle_key_event(
                &mut app,
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &ctx,
                Some(&vault.0),
                Some(&bridge),
            );
        }
        let _ = handle_key_event(
            &mut app,
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(!app.outliner.dirty, "expected clean after CAS save");
        let saved_disk =
            fs::read_to_string(&today_abs).unwrap_or_else(|e| panic!("read saved journal: {e}"));
        assert!(
            saved_disk.contains("Today entry [[arch]] OK"),
            "saved_disk={saved_disk:?}"
        );

        // /query populates last_query_rows and prints scrubbed row text.
        let _ = dispatch_submitted_line(
            &mut app,
            "/query {{query (task TODO)}}",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(
            app.chat_lines.iter().any(|l| l.contains("[query] rows=")),
            "chat_lines={:?}",
            app.chat_lines
        );

        // /graph swallows mutating outliner keys and Enter opens selected node.
        let _ = dispatch_submitted_line(&mut app, "/graph", &ctx, Some(&vault.0), Some(&bridge));
        let before_src = app.outliner.source_text.clone();
        let before_raw = app.outliner.raw_mode;
        let before_modal = app.outliner.block_stack_modal_open;
        for key in [
            KeyCode::Tab,
            KeyCode::Char(' '),
            KeyCode::Char('r'),
            KeyCode::Char('b'),
        ] {
            let _ = handle_key_event(
                &mut app,
                KeyEvent::new(key, KeyModifiers::NONE),
                &ctx,
                Some(&vault.0),
                Some(&bridge),
            );
        }
        assert_eq!(app.outliner.source_text, before_src);
        assert_eq!(app.outliner.raw_mode, before_raw);
        assert_eq!(app.outliner.block_stack_modal_open, before_modal);
        let expected_slug = app
            .outliner
            .selected_graph_slug()
            .unwrap_or_else(|| panic!("expected selected graph node"));
        let _ = handle_key_event(
            &mut app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert_eq!(
            app.outliner.view_mode,
            srx_tui::outliner::TuiOutlinerViewMode::Outliner
        );
        assert_eq!(app.outliner.active_slug, expected_slug);

        // /pages, /backlinks arch, /journal prev, and /journal next against live srxd.
        let _ = dispatch_submitted_line(&mut app, "/pages", &ctx, Some(&vault.0), Some(&bridge));
        assert!(
            app.chat_lines.iter().any(|l| l.contains("[pages] count=")),
            "chat_lines={:?}",
            app.chat_lines
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/backlinks arch",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[backlinks] target=arch")),
            "chat_lines={:?}",
            app.chat_lines
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/journal 2026-12-27",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert_eq!(app.outliner.active_rel_path, "journals/2026_12_27.md");
        let _ = dispatch_submitted_line(
            &mut app,
            "/journal prev",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert_eq!(app.outliner.active_rel_path, "journals/2026_12_26.md");
        let _ = dispatch_submitted_line(
            &mut app,
            "/journal next",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert_eq!(app.outliner.active_rel_path, "journals/2026_12_27.md");

        // /template standup inserts expanded blocks and persists via CAS.
        fs::write(
            vault.0.join("pages/templates.md"),
            "- Standup\n  template:: standup\n  template-including-parent:: false\n  - Daily focus <% today %>\n  - Blockers\n",
        )
        .unwrap_or_else(|e| panic!("write templates.md: {e}"));
        let _ = dispatch_submitted_line(
            &mut app,
            "/template standup",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[template] inserted 'standup' (2 lines)")),
            "chat_lines={:?}",
            app.chat_lines
        );
        let after_tpl = fs::read_to_string(vault.0.join("journals/2026_12_27.md"))
            .unwrap_or_else(|e| panic!("read after template: {e}"));
        assert!(
            after_tpl.contains("Daily focus [["),
            "after_tpl={after_tpl:?}"
        );
        assert!(after_tpl.contains("Blockers"), "after_tpl={after_tpl:?}");

        // /template (empty arg) discovers available templates.
        let discovered = srx_tui::TuiOutlinerState::list_vault_templates(&vault.0);
        assert!(
            discovered.iter().any(|t| t.eq_ignore_ascii_case("standup")),
            "discovered={discovered:?}"
        );
        let _ = dispatch_submitted_line(&mut app, "/template", &ctx, Some(&vault.0), Some(&bridge));
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[template] available:") && l.contains("standup")),
            "chat_lines={:?}",
            app.chat_lines
        );

        // /home opens configured default_home page; /favorite persists and /favorites lists it.
        fs::write(
            vault.0.join(".srx/logseq.toml"),
            "[outliner]\ndefault_home = \"arch\"\n",
        )
        .unwrap_or_else(|e| panic!("write logseq.toml: {e}"));
        let _ = dispatch_submitted_line(&mut app, "/home", &ctx, Some(&vault.0), Some(&bridge));
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[home] opened pages/arch.md")),
            "chat_lines={:?}",
            app.chat_lines
        );
        assert_eq!(app.outliner.active_rel_path, "pages/arch.md");

        let _ = dispatch_submitted_line(&mut app, "/favorite", &ctx, Some(&vault.0), Some(&bridge));
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[favorite] added arch")),
            "chat_lines={:?}",
            app.chat_lines
        );
        let logseq_toml = fs::read_to_string(vault.0.join(".srx/logseq.toml"))
            .unwrap_or_else(|e| panic!("read logseq.toml: {e}"));
        assert!(
            logseq_toml.contains("favorites = [\"arch\"]"),
            "logseq_toml={logseq_toml:?}"
        );
        let _ =
            dispatch_submitted_line(&mut app, "/favorites", &ctx, Some(&vault.0), Some(&bridge));
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[favorites] arch")),
            "chat_lines={:?}",
            app.chat_lines
        );

        // /delete-block removes focused subtree and persists via CAS save.
        let _ = dispatch_submitted_line(
            &mut app,
            "/journal 2026-12-27",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        let before_del = fs::read_to_string(vault.0.join("journals/2026_12_27.md"))
            .unwrap_or_else(|e| panic!("read before delete: {e}"));
        assert!(before_del.contains("Blockers"));
        let blockers_idx = app
            .outliner
            .block_tree
            .blocks
            .iter()
            .position(|b| {
                let s = b.content_range.start.0 as usize;
                let e = (b.content_range.end.0 as usize).min(app.outliner.source_text.len());
                app.outliner
                    .source_text
                    .get(s..e)
                    .is_some_and(|t| t.contains("Blockers"))
            })
            .unwrap_or_else(|| panic!("expected Blockers block"));
        app.outliner.focused_block = blockers_idx;
        let _ = dispatch_submitted_line(
            &mut app,
            "/delete-block",
            &ctx,
            Some(&vault.0),
            Some(&bridge),
        );
        assert!(
            app.chat_lines
                .iter()
                .any(|l| l.contains("[outliner] deleted focused subtree")),
            "chat_lines={:?}",
            app.chat_lines
        );
        let after_del = fs::read_to_string(vault.0.join("journals/2026_12_27.md"))
            .unwrap_or_else(|e| panic!("read after delete: {e}"));
        assert!(!after_del.contains("Blockers"), "after_del={after_del:?}");
    }

    #[test]
    fn outliner_safe_read_vault_file_rejects_symlinks_and_oversize() {
        let vault = temp_dir("safe-read-vault");
        let outside = temp_dir("safe-read-outside");
        seed_vault(&vault.0);

        let missing = srx_tui::TuiOutlinerState::safe_read_vault_file(&vault.0, "pages/missing.md")
            .unwrap_or_else(|e| panic!("missing should be Ok(None): {e}"));
        assert!(missing.is_none());

        let regular = srx_tui::TuiOutlinerState::safe_read_vault_file(&vault.0, "pages/arch.md")
            .unwrap_or_else(|e| panic!("regular should be Ok(Some): {e}"));
        assert!(regular.is_some_and(|s| s.contains("Architecture overview")));

        let secret_file = outside.0.join("secret.md");
        fs::write(&secret_file, "- Secret outside vault\n")
            .unwrap_or_else(|e| panic!("write outside: {e}"));
        std::os::unix::fs::symlink(&secret_file, vault.0.join("pages/link.md"))
            .unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(
            srx_tui::TuiOutlinerState::safe_read_vault_file(&vault.0, "pages/link.md").is_err(),
            "symlink note must be rejected"
        );

        let huge = vec![b'x'; (600 * 1024) + 1];
        fs::write(vault.0.join("pages/huge.md"), huge)
            .unwrap_or_else(|e| panic!("write huge: {e}"));
        assert!(
            srx_tui::TuiOutlinerState::safe_read_vault_file(&vault.0, "pages/huge.md").is_err(),
            "oversized note must be rejected"
        );
    }
}
