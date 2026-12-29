#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Standalone CLI entry point for `srx-computer` self-testing and diagnostics.

use ed25519_dalek::SigningKey;
use srx_computer::{
    ComputerControl, DryRunAccessibilityBackend, DryRunEmulatorRunner, EmulatorKind,
    GuardedComputerController, InputEvent, KEY_A, KEY_ESC, KEY_Q, MOD_ALT, MOD_CTRL, MOD_META,
    MOD_SHIFT, OsPlatform, OverlayAnnotationKind, OverlayRect, OverlayScene, WindowInfo,
    sign_helper_manifest,
};
use srx_policy::{CedarPolicyEngine, PolicyContext};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, SandboxTier, SessionId, Sha256Digest,
    SurfaceKind, TrustRank,
};
use std::env;
use std::future::Future;
use std::pin::pin;
use std::process::ExitCode;
use std::task::{Context, Poll, Waker};

fn poll_ready<F: Future>(fut: F) -> Result<F::Output, String> {
    let mut cx = Context::from_waker(Waker::noop());
    match pin!(fut).poll(&mut cx) {
        Poll::Ready(out) => Ok(out),
        Poll::Pending => {
            Err("unexpected Pending from synchronous ComputerControl future".to_owned())
        }
    }
}

fn print_help() {
    println!(
        "srx-computer {} — three-OS accessibility guard and verified emulator interop\n\n\
         USAGE:\n\
         \x20 srx-computer --help        Show this help message\n\
         \x20 srx-computer --version     Show crate version\n\
         \x20 srx-computer --self-test          Verify default-off, INV-GUI-10, chords, Cedar, helper signing, and overlays\n\
         \x20 srx-computer overlay-demo [--json] Emit a sample overlay scene with INV-GUI-10 redaction",
        env!("CARGO_PKG_VERSION")
    );
}

fn sample_policy_ctx(tainted: bool) -> PolicyContext {
    PolicyContext {
        session_id: SessionId([1u8; 16]),
        autonomy_mode: AutonomyMode::SupervisedWave,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: tainted,
        action_consumes_tainted_input: tainted,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::VerifiedArtifact,
        action_risk: ActionRisk::LocalReversible,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::DesktopGui,
        peer_role: "Operator".to_owned(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn run_self_test() -> Result<String, String> {
    let signing_key = SigningKey::from_bytes(&[0x42u8; 32]);
    let verifying_key = signing_key.verifying_key().to_bytes();
    let backend = DryRunAccessibilityBackend::new(OsPlatform::current());
    let target = WindowInfo {
        window_id: 101,
        owner_app: "Notes".to_owned(),
        bundle_or_class_id: "com.apple.Notes".to_owned(),
        title: "Scratch".to_owned(),
        is_sharbh_window: false,
        is_os_security_or_tcc_dialog: false,
        is_cedar_approval_modal: false,
    };
    let sharbh = WindowInfo {
        window_id: 102,
        owner_app: "Sharbh".to_owned(),
        bundle_or_class_id: "dev.sharbh.srx-ui".to_owned(),
        title: "Workspace".to_owned(),
        is_sharbh_window: true,
        is_os_security_or_tcc_dialog: false,
        is_cedar_approval_modal: false,
    };
    let tcc = WindowInfo {
        window_id: 103,
        owner_app: "UserNotificationCenter".to_owned(),
        bundle_or_class_id: "com.apple.UserNotificationCenter".to_owned(),
        title: "Accessibility Permission".to_owned(),
        is_sharbh_window: false,
        is_os_security_or_tcc_dialog: true,
        is_cedar_approval_modal: false,
    };
    backend
        .register_window(target.clone())
        .map_err(|e| e.to_string())?;
    backend
        .register_window(sharbh.clone())
        .map_err(|e| e.to_string())?;
    backend
        .register_window(tcc.clone())
        .map_err(|e| e.to_string())?;

    let engine = CedarPolicyEngine::new(verifying_key).map_err(|e| e.to_string())?;
    let ctrl = GuardedComputerController::new(
        backend,
        DryRunEmulatorRunner::new(),
        engine,
        sample_policy_ctx(false),
        1_000,
        verifying_key,
    );

    if poll_ready(ctrl.send_input(
        101,
        InputEvent::KeyPress {
            key_code: KEY_A,
            mods: 0,
        },
    ))?
    .is_ok()
    {
        return Err("default-off gate allowed input".to_owned());
    }
    ctrl.register_redacted_window(
        &sharbh,
        OverlayRect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        },
    )
    .map_err(|e| e.to_string())?;
    ctrl.enable_with_operator_opt_in("grant-self-test".to_owned())
        .map_err(|e| e.to_string())?;
    if ctrl.allow_window(&sharbh).is_ok() || ctrl.allow_window(&tcc).is_ok() {
        return Err("allowlist accepted Sharbh or TCC window".to_owned());
    }
    ctrl.allow_window(&target).map_err(|e| e.to_string())?;
    if poll_ready(ctrl.send_input(
        101,
        InputEvent::KeyPress {
            key_code: KEY_Q,
            mods: MOD_META,
        },
    ))?
    .is_ok()
    {
        return Err("destructive chord Cmd+Q was not blocked".to_owned());
    }
    ctrl.set_cedar_modal_open(true).map_err(|e| e.to_string())?;
    if poll_ready(ctrl.send_input(101, InputEvent::PointerClick { button: 1 }))?.is_ok() {
        return Err("Cedar modal open did not pause input".to_owned());
    }
    ctrl.set_cedar_modal_open(false)
        .map_err(|e| e.to_string())?;
    poll_ready(ctrl.send_input(
        101,
        InputEvent::KeyPress {
            key_code: KEY_A,
            mods: 0,
        },
    ))?
    .map_err(|e| format!("expected safe input pass: {e}"))?;

    let scene_active = ctrl.overlay_scene(1_000).map_err(|e| e.to_string())?;
    if !scene_active.active
        || !scene_active.annotations.iter().any(|a| {
            a.kind == OverlayAnnotationKind::RedactedRegion && a.label == "redacted:inv-gui-10"
        })
        || !scene_active
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::KeypressBadge && a.label == "key:0x0041")
    {
        return Err("overlay scene missing active/redacted/keypress annotations".to_owned());
    }

    let frame = poll_ready(ctrl.capture_frame(64))?.map_err(|e| format!("capture_frame: {e}"))?;
    if frame.is_empty() {
        return Err("capture_frame returned empty bytes".to_owned());
    }

    let manifest = sign_helper_manifest(
        &signing_key,
        "scrcpy".to_owned(),
        "3.1.0".to_owned(),
        Sha256Digest([0xAA; 32]),
        "https://releases.sharbh.dev/scrcpy/3.1.0".to_owned(),
    );
    poll_ready(ctrl.launch_emulator(EmulatorKind::AndroidScrcpy, &manifest))?
        .map_err(|e| format!("launch_emulator: {e}"))?;
    let mut forged = manifest;
    forged.ed25519_sig[0] ^= 0xFF;
    if poll_ready(ctrl.launch_emulator(EmulatorKind::AndroidScrcpy, &forged))?.is_ok() {
        return Err("forged helper manifest was accepted".to_owned());
    }

    if poll_ready(ctrl.send_input(
        101,
        InputEvent::KeyPress {
            key_code: KEY_ESC,
            mods: MOD_CTRL | MOD_ALT | MOD_SHIFT,
        },
    ))?
    .is_ok()
    {
        return Err("hardware emergency stop chord did not trigger".to_owned());
    }

    let scene_estop = ctrl.overlay_scene(1_000).map_err(|e| e.to_string())?;
    if !scene_estop.emergency_stop_active
        || !scene_estop
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::EmergencyStopBanner)
    {
        return Err("overlay scene missing emergency stop banner".to_owned());
    }

    Ok(
        "srx-computer self-test OK: default_off=pass allowlist=pass chords=pass modal=pass cedar=pass emulator=pass estop=pass overlay=pass"
            .to_owned(),
    )
}

fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn overlay_scene_to_json(scene: &OverlayScene) -> String {
    let badge = match &scene.grant_badge {
        Some(b) => json_escape(b),
        None => "null".to_owned(),
    };
    let pointer = match scene.pointer_pos {
        Some((x, y)) => format!("[{x},{y}]"),
        None => "null".to_owned(),
    };
    let anns: Vec<String> = scene
        .annotations
        .iter()
        .map(|a| {
            let win = match a.window_id {
                Some(id) => id.to_string(),
                None => "null".to_owned(),
            };
            let rect = match a.rect {
                Some(r) => format!(
                    "{{\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}",
                    r.x, r.y, r.width, r.height
                ),
                None => "null".to_owned(),
            };
            let exp = match a.expires_ns {
                Some(e) => e.to_string(),
                None => "null".to_owned(),
            };
            format!(
                "{{\"id\":{},\"kind\":\"{:?}\",\"window_id\":{win},\"rect\":{rect},\"label\":{},\"created_ns\":{},\"expires_ns\":{exp}}}",
                a.id,
                a.kind,
                json_escape(&a.label),
                a.created_ns
            )
        })
        .collect();
    format!(
        "{{\"revision\":{},\"active\":{},\"emergency_stop_active\":{},\"cedar_modal_paused\":{},\"grant_badge\":{badge},\"pointer_pos\":{pointer},\"annotations\":[{}]}}",
        scene.revision,
        scene.active,
        scene.emergency_stop_active,
        scene.cedar_modal_paused,
        anns.join(",")
    )
}

fn run_overlay_demo() -> Result<OverlayScene, String> {
    let signing_key = SigningKey::from_bytes(&[0x42u8; 32]);
    let verifying_key = signing_key.verifying_key().to_bytes();
    let backend = DryRunAccessibilityBackend::new(OsPlatform::current());
    let target = WindowInfo {
        window_id: 201,
        owner_app: "Notes".to_owned(),
        bundle_or_class_id: "com.apple.Notes".to_owned(),
        title: "Demo".to_owned(),
        is_sharbh_window: false,
        is_os_security_or_tcc_dialog: false,
        is_cedar_approval_modal: false,
    };
    let sharbh = WindowInfo {
        window_id: 202,
        owner_app: "Sharbh".to_owned(),
        bundle_or_class_id: "dev.sharbh.srx-ui".to_owned(),
        title: "Workbench".to_owned(),
        is_sharbh_window: true,
        is_os_security_or_tcc_dialog: false,
        is_cedar_approval_modal: false,
    };
    backend
        .register_window(target.clone())
        .map_err(|e| e.to_string())?;
    backend
        .register_window(sharbh.clone())
        .map_err(|e| e.to_string())?;
    let engine = CedarPolicyEngine::new(verifying_key).map_err(|e| e.to_string())?;
    let ctrl = GuardedComputerController::new(
        backend,
        DryRunEmulatorRunner::new(),
        engine,
        sample_policy_ctx(false),
        1_000,
        verifying_key,
    );
    ctrl.register_redacted_window(
        &sharbh,
        OverlayRect {
            x: 0,
            y: 0,
            width: 800,
            height: 600,
        },
    )
    .map_err(|e| e.to_string())?;
    ctrl.enable_with_operator_opt_in("grant-overlay-demo".to_owned())
        .map_err(|e| e.to_string())?;
    ctrl.allow_window(&target).map_err(|e| e.to_string())?;
    ctrl.send_input_sync(201, InputEvent::PointerMove { x: 120, y: 240 })
        .map_err(|e| e.to_string())?;
    ctrl.send_input_sync(
        201,
        InputEvent::KeyPress {
            key_code: KEY_A,
            mods: 0,
        },
    )
    .map_err(|e| e.to_string())?;
    ctrl.overlay_scene(1_000).map_err(|e| e.to_string())
}

const MAX_CLI_ERR_DISPLAY_CHARS: usize = 128;

use srx_proto::is_invisible_format as is_invisible_format_cli;

fn sanitize_cli_args(args: &[&str]) -> String {
    let raw = args.join(" ");
    let mut chars = raw.chars().peekable();
    let mut out = String::new();
    let mut count = 0usize;
    let mut truncated = false;
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for c in chars.by_ref() {
                        if ('\u{0040}'..='\u{007E}').contains(&c) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' && chars.peek() == Some(&'\\') {
                            let _ = chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    let _ = chars.next();
                }
                None => {}
            }
            continue;
        }
        if ch.is_control() || is_invisible_format_cli(ch) {
            continue;
        }
        if count >= MAX_CLI_ERR_DISPLAY_CHARS {
            truncated = true;
            break;
        }
        out.push(ch);
        count += 1;
    }
    if truncated {
        out.push_str("...");
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CliCommand {
    Help,
    Version,
    SelfTest,
    OverlayDemo { json: bool },
}

fn parse_cli_args(args: &[&str]) -> Result<CliCommand, String> {
    match args {
        [] | ["--help" | "-h"] => Ok(CliCommand::Help),
        ["--version" | "-V"] => Ok(CliCommand::Version),
        ["--self-test"] => Ok(CliCommand::SelfTest),
        ["overlay-demo"] => Ok(CliCommand::OverlayDemo { json: false }),
        ["overlay-demo", "--json"] => Ok(CliCommand::OverlayDemo { json: true }),
        _ => Err(format!(
            "error: unrecognized arguments: {}",
            sanitize_cli_args(args)
        )),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match parse_cli_args(&refs) {
        Ok(CliCommand::Help) => {
            print_help();
            ExitCode::SUCCESS
        }
        Ok(CliCommand::Version) => {
            println!("srx-computer {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(CliCommand::SelfTest) => match run_self_test() {
            Ok(msg) => {
                println!("{msg}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("srx-computer self-test FAILED: {err}");
                ExitCode::FAILURE
            }
        },
        Ok(CliCommand::OverlayDemo { json: false }) => match run_overlay_demo() {
            Ok(scene) => {
                println!(
                    "srx-computer overlay-demo: rev={} active={} annotations={}",
                    scene.revision,
                    scene.active,
                    scene.annotations.len()
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("srx-computer overlay-demo FAILED: {err}");
                ExitCode::FAILURE
            }
        },
        Ok(CliCommand::OverlayDemo { json: true }) => match run_overlay_demo() {
            Ok(scene) => {
                println!("{}", overlay_scene_to_json(&scene));
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("srx-computer overlay-demo FAILED: {err}");
                ExitCode::FAILURE
            }
        },
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CliCommand, MAX_CLI_ERR_DISPLAY_CHARS, parse_cli_args, sanitize_cli_args};

    #[test]
    fn parse_cli_args_accepts_known_flags_and_rejects_trailing() {
        assert_eq!(parse_cli_args(&[]), Ok(CliCommand::Help));
        assert_eq!(parse_cli_args(&["--help"]), Ok(CliCommand::Help));
        assert_eq!(parse_cli_args(&["-h"]), Ok(CliCommand::Help));
        assert_eq!(parse_cli_args(&["--version"]), Ok(CliCommand::Version));
        assert_eq!(parse_cli_args(&["-V"]), Ok(CliCommand::Version));
        assert_eq!(parse_cli_args(&["--self-test"]), Ok(CliCommand::SelfTest));
        assert_eq!(
            parse_cli_args(&["overlay-demo"]),
            Ok(CliCommand::OverlayDemo { json: false })
        );
        assert_eq!(
            parse_cli_args(&["overlay-demo", "--json"]),
            Ok(CliCommand::OverlayDemo { json: true })
        );
        assert!(parse_cli_args(&["--help", "extra"]).is_err());
        assert!(parse_cli_args(&["--version", "extra"]).is_err());
        assert!(parse_cli_args(&["overlay-demo", "--json", "extra"]).is_err());
    }

    #[test]
    fn sanitize_cli_args_strips_escapes_invisibles_and_truncates() {
        let dirty = [
            "bad\x1b[31mred\x1b[0m",
            "\x1b]52;c;secret\x07",
            "\x1bP1+q544e\x1b\\ok",
            "\x1b_apc\x1b\\\x1b^pm\x1b\\\x1bXsos\x1b\\",
            "a\u{202E}b\u{E0041}c\u{3164}d\n\r\t",
        ];
        let clean = sanitize_cli_args(&dirty);
        assert!(!clean.contains('\x1b'));
        assert!(!clean.contains("secret"));
        assert!(!clean.contains("544e"));
        assert!(!clean.contains("apc"));
        assert!(!clean.contains('\u{202E}'));
        assert!(!clean.contains('\u{E0041}'));
        assert!(!clean.contains('\u{3164}'));
        assert!(!clean.contains('\n'));
        assert!(clean.contains("badred"));
        assert!(clean.contains("ok"));
        assert!(clean.contains("abcd"));

        let long_arg = "x".repeat(MAX_CLI_ERR_DISPLAY_CHARS + 50);
        let err = parse_cli_args(&[&long_arg]).err().unwrap_or_default();
        assert!(err.ends_with("..."));
        assert!(
            err.len() <= "error: unrecognized arguments: ".len() + MAX_CLI_ERR_DISPLAY_CHARS + 3
        );
    }
}
