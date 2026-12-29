#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Tests for additive `G16` `N-1` `StranglerSeam` air-gap and proximity view models.

use srx_kit::{
    AIRGAP_BADGE_LOCAL, AirgapExportReceiptView, AirgapSurfaceView, PROXIMITY_BADGE_ACTIVE,
    PROXIMITY_CONTROLLER_POWER_DISCLOSURE, PROXIMITY_HOSTNAME_EXPOSURE_WARNING,
    PROXIMITY_OVERSIZE_FALLBACK_HINT, ProximityPairingSheetView, ProximitySurfaceView,
    sanitize_lane_b_display,
};
use srx_proto::{EgressTier, HostRadioAdvisory, ProximityPosture};

#[test]
fn airgap_and_proximity_surface_views_reflect_posture() {
    let airgap = AirgapSurfaceView::from_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Clear);
    assert_eq!(airgap.badge_label, AIRGAP_BADGE_LOCAL);
    assert_eq!(airgap.egress_tier, EgressTier::AirgapLocal);
    assert_eq!(airgap.radio_advisory, HostRadioAdvisory::Clear);
    assert!(airgap.lane_b_diff_sanitized);
    assert!(airgap.pending_receipt.is_none());

    let sheet = ProximityPairingSheetView {
        peer_short_fingerprint: "deadbeef".to_owned(),
        session_ttl_secs: 14_400,
        foreground_manual_only: true,
    };
    let active = ProximitySurfaceView::active(1_800, Some(sheet.clone()));
    assert!(active.radio_active);
    assert_eq!(active.posture, ProximityPosture::PairedTeamDtn);
    assert_eq!(active.badge_label, PROXIMITY_BADGE_ACTIVE);
    assert_eq!(active.ttl_remaining_secs, 1_800);
    assert_eq!(
        active.hostname_exposure_warning,
        PROXIMITY_HOSTNAME_EXPOSURE_WARNING
    );
    assert_eq!(
        active.controller_power_disclosure,
        PROXIMITY_CONTROLLER_POWER_DISCLOSURE
    );
    assert_eq!(
        active.oversize_fallback_hint,
        PROXIMITY_OVERSIZE_FALLBACK_HINT
    );
    assert_eq!(active.pairing_sheet, Some(sheet));

    let overridden = ProximitySurfaceView::for_airgap_override();
    assert!(!overridden.radio_active);
    assert_eq!(overridden.posture, ProximityPosture::Disabled);
    assert_eq!(overridden.ttl_remaining_secs, 0);
    assert!(overridden.badge_label.is_empty());
    assert!(overridden.pairing_sheet.is_none());
}

#[test]
fn g16_n_minus_1_json_ignores_unknown_and_defaults_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    // Missing fields fall back to fail-closed AirgapLocal + Partial.
    let airgap_empty: AirgapSurfaceView = serde_json::from_str("{}")?;
    assert_eq!(airgap_empty.egress_tier, EgressTier::AirgapLocal);
    assert_eq!(airgap_empty.radio_advisory, HostRadioAdvisory::Partial);
    assert!(airgap_empty.lane_b_diff_sanitized);
    assert_eq!(airgap_empty.badge_label, AIRGAP_BADGE_LOCAL);

    // Unknown future fields are ignored cleanly without breaking N-1 decoders.
    let airgap_future: AirgapSurfaceView =
        serde_json::from_str(r#"{"egress_tier":1,"future_v2_field":"ignored"}"#)?;
    assert_eq!(airgap_future.egress_tier, EgressTier::LanVpnMesh);
    assert_eq!(airgap_future.radio_advisory, HostRadioAdvisory::Partial);

    let prox_future: ProximitySurfaceView = serde_json::from_str(r#"{"future_mesh_flag":true}"#)?;
    assert_eq!(prox_future.posture, ProximityPosture::Disabled);
    assert!(!prox_future.radio_active);
    assert_eq!(
        prox_future.oversize_fallback_hint,
        PROXIMITY_OVERSIZE_FALLBACK_HINT
    );
    Ok(())
}

#[test]
fn sanitize_lane_b_display_strips_ansi_control_and_bidi() {
    let raw = "\x1b[32m+clean\x1b[0m\tval\n\x1b]0;title\x07\x1b]8;;https://example.invalid\x1b\\ok\u{202E}rlo\u{200B}zw\x00\u{0085}utf8";
    assert_eq!(sanitize_lane_b_display(raw), "+clean\tval\nokrlozwutf8");
    assert_eq!(sanitize_lane_b_display("\x1b[31\n+added"), "\n+added");
    assert_eq!(sanitize_lane_b_display("\u{009B}31\n+added"), "\n+added");
}

#[test]
fn receipt_pairing_and_proximity_views_validate_fail_closed() {
    let valid_receipt = AirgapExportReceiptView {
        receipt_id: "rcpt-01:ok".to_owned(),
        issuer_key_id: "org-key_1.0".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 600,
    };
    assert_eq!(valid_receipt.validate(), Ok(()));
    for bad_id in [
        "",
        ".",
        "..",
        "-flag",
        "a..b",
        "a/b",
        "a".repeat(65).as_str(),
    ] {
        assert!(
            AirgapExportReceiptView {
                receipt_id: bad_id.to_owned(),
                ..valid_receipt.clone()
            }
            .validate()
            .is_err()
        );
    }
    for bad_issuer in [
        "",
        ".",
        "..",
        "-flag",
        "a..b",
        "a b",
        "k".repeat(129).as_str(),
    ] {
        assert!(
            AirgapExportReceiptView {
                issuer_key_id: bad_issuer.to_owned(),
                ..valid_receipt.clone()
            }
            .validate()
            .is_err()
        );
    }
    for bad_exp in [0, AirgapExportReceiptView::MAX_EXPIRES_IN_SECS + 1] {
        assert!(
            AirgapExportReceiptView {
                expires_in_secs: bad_exp,
                ..valid_receipt.clone()
            }
            .validate()
            .is_err()
        );
    }

    let valid_sheet = ProximityPairingSheetView {
        peer_short_fingerprint: "ab12 cd34".to_owned(),
        session_ttl_secs: 600,
        foreground_manual_only: true,
    };
    assert_eq!(valid_sheet.validate(), Ok(()));
    assert!(
        ProximityPairingSheetView {
            foreground_manual_only: false,
            ..valid_sheet.clone()
        }
        .validate()
        .is_err()
    );
    for bad_ttl in [0, ProximityPairingSheetView::MAX_TTL_SECS + 1] {
        assert!(
            ProximityPairingSheetView {
                session_ttl_secs: bad_ttl,
                ..valid_sheet.clone()
            }
            .validate()
            .is_err()
        );
    }
    for bad_fp in [
        "",
        " ab12",
        "-dash",
        "ab\u{202E}12",
        "ab\x0712",
        "ab\u{00A0}12",
    ] {
        assert!(
            ProximityPairingSheetView {
                peer_short_fingerprint: bad_fp.to_owned(),
                ..valid_sheet.clone()
            }
            .validate()
            .is_err()
        );
    }

    assert_eq!(
        ProximitySurfaceView::active(0, Some(valid_sheet.clone())),
        ProximitySurfaceView::disabled()
    );
    let bad_sheet = ProximityPairingSheetView {
        peer_short_fingerprint: "-bad".to_owned(),
        ..valid_sheet.clone()
    };
    let dropped = ProximitySurfaceView::active(600, Some(bad_sheet.clone()));
    assert!(dropped.is_active_posture_valid());
    assert!(dropped.pairing_sheet.is_none());
    assert_eq!(dropped.validate(), Ok(()));

    let mut active_bad_sheet = ProximitySurfaceView::active(600, None);
    active_bad_sheet.pairing_sheet = Some(bad_sheet);
    assert!(active_bad_sheet.validate().is_err());

    let mut inactive_with_sheet = ProximitySurfaceView::disabled();
    inactive_with_sheet.pairing_sheet = Some(valid_sheet);
    assert!(inactive_with_sheet.validate().is_err());
}
