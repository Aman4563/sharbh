#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Headless `wasm32`-clean assurance banner view models (`SRX-ASSURE-03`).

use serde::{Deserialize, Serialize};
use srx_proto::{AssuranceCardExtV1, TrustRank};

/// Visual severity tone for an assurance banner across all six surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssuranceBannerTone {
    Passed,
    ReviewNeeded,
    Blocked,
}

impl AssuranceBannerTone {
    /// Canonical plain-English headline for this tone.
    pub const fn headline(self) -> &'static str {
        match self {
            Self::Passed => "Passed",
            Self::ReviewNeeded => "Review Needed",
            Self::Blocked => "Blocked",
        }
    }
}

/// Cross-surface banner model shared by CLI, TUI, Desktop GUI, Web, Mobile/Tablet, and `--kiosk-tv`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssuranceBannerViewModel {
    pub tone: AssuranceBannerTone,
    pub headline: String,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taint_label: Option<String>,
}

fn sanitize_banner_text(input: &str) -> String {
    crate::controls::sanitize_scrubbed_bounded(
        input,
        crate::catalog_batch4_composites::MAX_ALERT_TEXT_BYTES,
    )
}

fn trust_rank_label(rank: TrustRank) -> &'static str {
    match rank {
        TrustRank::UntrustedExternal => "UntrustedExternal",
        TrustRank::RepoUnverified => "RepoUnverified",
        TrustRank::ToolOutput => "ToolOutput",
        TrustRank::VerifiedArtifact => "VerifiedArtifact",
        TrustRank::OperatorSigned => "OperatorSigned",
    }
}

/// Builds a sanitized [`AssuranceBannerViewModel`] with optional per-approval taint provenance.
pub fn format_assurance_banner(
    tone: AssuranceBannerTone,
    detail: &str,
    ext: Option<&AssuranceCardExtV1>,
) -> AssuranceBannerViewModel {
    let taint_label = ext.map(|e| {
        format!(
            "{}: {}",
            trust_rank_label(e.source_trust_rank),
            sanitize_banner_text(&e.taint_origin_label)
        )
    });
    AssuranceBannerViewModel {
        tone,
        headline: tone.headline().to_owned(),
        detail: sanitize_banner_text(detail),
        taint_label,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::ASSURANCE_CARD_EXT_SCHEMA_VER;

    #[test]
    fn kit_assurance_builds_without_editor_feature() {
        let ext = AssuranceCardExtV1 {
            schema_ver: ASSURANCE_CARD_EXT_SCHEMA_VER,
            source_trust_rank: TrustRank::UntrustedExternal,
            taint_origin_label: "pr-diff".to_owned(),
        };
        let model = format_assurance_banner(
            AssuranceBannerTone::ReviewNeeded,
            "Review\u{202E} required",
            Some(&ext),
        );
        assert_eq!(model.headline, "Review Needed");
        assert_eq!(model.detail, "Review required");
        assert_eq!(
            model.taint_label.as_deref(),
            Some("UntrustedExternal: pr-diff")
        );

        let clean = format_assurance_banner(AssuranceBannerTone::Passed, "All checks ok", None);
        assert_eq!(clean.headline, "Passed");
        assert_eq!(clean.taint_label, None);

        let blocked = format_assurance_banner(AssuranceBannerTone::Blocked, "Secret found", None);
        assert_eq!(blocked.headline, "Blocked");
    }

    #[test]
    fn adr0034_assurance_banner_strips_fillers_and_tag_chars() {
        assert_eq!(
            sanitize_banner_text("ok\u{00AD}\u{180E}\u{3164}\u{FFA0}\u{202E}\u{E0061}txt"),
            "oktxt"
        );
    }

    #[test]
    fn m34_assurance_banner_bounds_raw_scan_and_redacts_split_secrets() {
        let padding = "x".repeat(128 * 1024);
        let hostile = format!("Alert \x1b[31mghp_1234\n567890abcdef\u{202E}\u{0600} {padding}");
        let ext = AssuranceCardExtV1 {
            schema_ver: ASSURANCE_CARD_EXT_SCHEMA_VER,
            source_trust_rank: TrustRank::UntrustedExternal,
            taint_origin_label: hostile.clone(),
        };
        let model = format_assurance_banner(AssuranceBannerTone::Blocked, &hostile, Some(&ext));
        assert!(model.detail.len() <= crate::catalog_batch4_composites::MAX_ALERT_TEXT_BYTES);
        assert!(!model.detail.contains("567890abcdef"));
        assert!(!model.detail.chars().any(crate::is_unsafe_ui_char));
        let taint = model
            .taint_label
            .as_deref()
            .unwrap_or_else(|| panic!("expected taint_label"));
        let taint_body = taint
            .strip_prefix("UntrustedExternal: ")
            .unwrap_or_else(|| panic!("expected trust rank prefix: {taint:?}"));
        assert!(taint_body.len() <= crate::catalog_batch4_composites::MAX_ALERT_TEXT_BYTES);
        assert!(!taint_body.contains("567890abcdef"));
        assert!(!taint_body.chars().any(crate::is_unsafe_ui_char));
    }
}
