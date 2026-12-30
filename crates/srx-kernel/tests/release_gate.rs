#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Checkpoint `0F` release gate: no config layer resolves to `DarkFactory` (#1478).

use srx_kernel::{AutonomyMode, ConfigResolver, DefaultConfigResolver, KernelError};

const DARK: &str = r#"{"autonomy":"DarkFactory"}"#;

fn assert_locked(result: Result<srx_kernel::SecurityAxes, KernelError>, layer: &str) {
    match result {
        Err(KernelError::ConfigWeakenDenied(msg)) => {
            assert!(
                msg.contains("checkpoint 0F") || msg == "autonomy",
                "{layer}: {msg}"
            );
        }
        other => panic!("{layer}: expected refusal, got {other:?}"),
    }
}

#[test]
fn user_global_and_cli_layers_cannot_select_dark_factory() {
    let resolver = DefaultConfigResolver;
    for (layer, result) in [
        (
            "user-global",
            resolver.resolve(None, None, None, Some(DARK), false),
        ),
        ("cli", resolver.resolve(None, Some(DARK), None, None, false)),
    ] {
        match result {
            Err(KernelError::ConfigWeakenDenied(msg)) => {
                assert!(msg.contains("checkpoint 0F"), "{layer}: {msg}");
            }
            other => panic!("{layer}: expected refusal, got {other:?}"),
        }
    }
}

#[test]
fn repo_config_cannot_unlock_dark_factory() {
    let resolver = DefaultConfigResolver;
    assert_locked(
        resolver.resolve(None, None, Some(DARK), None, true),
        "trusted repo",
    );
    assert_locked(
        resolver.resolve(None, None, Some(DARK), Some(DARK), true),
        "trusted repo over user",
    );
    let ignored = resolver
        .resolve(None, None, Some(DARK), None, false)
        .unwrap_or_else(|e| panic!("untrusted repo layer is ignored: {e}"));
    assert!(ignored.autonomy <= AutonomyMode::SupervisedWave);
}

#[test]
fn supervised_wave_still_resolves() {
    let axes = DefaultConfigResolver
        .resolve(
            None,
            Some(r#"{"autonomy":"SupervisedWave"}"#),
            None,
            None,
            false,
        )
        .unwrap_or_else(|e| panic!("resolve: {e}"));
    assert_eq!(axes.autonomy, AutonomyMode::SupervisedWave);
}
