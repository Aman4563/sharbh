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
    input
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(
                    c,
                    '\u{061C}'
                        | '\u{200E}'
                        | '\u{200F}'
                        | '\u{202A}'..='\u{202E}'
                        | '\u{2066}'..='\u{2069}'
                        | '\u{E0000}'..='\u{E007F}'
                )
        })
        .collect()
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
}
