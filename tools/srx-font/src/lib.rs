//! Zero-dependency pure-Rust clean-room Apache-2.0 Nerd Font compiler, patcher, and SFNT verifier.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

pub mod devanagari;
#[path = "../../../crates/srx-icons/src/file_icons.rs"]
pub mod file_icons;
pub mod foundry;
pub mod hinting;
pub mod icon_preview;
#[path = "../../../crates/srx-icons/src/ir.rs"]
pub mod ir;
pub mod latin;
pub mod ligatures;
pub mod masters;
pub mod math;
pub mod nerd;
#[path = "../../../crates/srx-icons/src/nerd_vectors.rs"]
pub mod nerd_vectors;
pub mod outline;
pub mod patch;
pub mod scripts;
pub mod sfnt;
pub mod sha256;
pub mod specimen;
pub mod svg;
#[path = "../../../crates/srx-icons/src/trinity_vectors.rs"]
pub mod trinity_vectors;
#[path = "../../../crates/srx-icons/src/ui_icons.rs"]
pub mod ui_icons;
pub mod variants;

pub use devanagari::{
    DEVA_ABOVE_MARKS, DEVA_BELOW_MARKS, DEVA_RAKAR_ANCHOR, DEVA_REPHA_ANCHOR, DevanagariLigature,
    build_devanagari, build_devanagari_conjuncts, build_devanagari_half_forms,
    build_devanagari_matra_i_wide, build_devanagari_rakar_forms, build_devanagari_rakar_mark,
    build_devanagari_repha_mark,
};
pub use file_icons::{FILE_ICON_SPECS, FileIcon, FileIconSpec, total_file_vector_bytes};
pub use foundry::{
    FOUNDRY_ASSETS, FOUNDRY_LATIN_UNICODE_RANGE, FOUNDRY_MONO_LATIN_CORE_RANGE,
    FOUNDRY_MONO_LATIN_REGULAR_RANGE, FOUNDRY_SANS_LATIN_CORE_RANGE,
    FOUNDRY_SANS_LATIN_REGULAR_RANGE, FOUNDRY_SCRIPTS_UNICODE_RANGE, FOUNDRY_SPDX,
    FoundryAssetSpec, FoundryBundle, FoundryPatchOpts, build_all_variants_with_foundry,
    build_all_web_subsets_with_foundry, fetch_foundry_assets, foundry_latin_codepoints,
    subset_and_patch_foundry_ttf, subset_and_patch_foundry_ttf_with_ligatures,
};
pub use hinting::{BytecodeStats, HintMetrics, verify_y_only_bytecode};
pub use icon_preview::render_icon_preview_html;
pub use ir::{
    IconStyle, OpticalSize, render_android_vector_drawable, render_svg, validate_bytecode,
};
pub use latin::{FontStyle, FontWeight, GeneratedGlyph, GlyphMetricMode, TypefaceMaster};
pub use masters::{MasterContour, MasterGlyph, MonoMetrics, SansMetrics, interpolate_master};
pub use nerd::{NERD_V3_COMPAT_SPECS, SHARBH_PUA_END, SHARBH_PUA_SPECS, SHARBH_PUA_START};
pub use nerd_vectors::{NERD_V3_COMPAT_VECTORS, total_nerd_vector_bytes, unique_nerd_vector_bytes};
pub use outline::{
    ASCENDER, CAP_HEIGHT, DESCENDER, ITALIC_SLANT_TAN, MONO_ADVANCE, NORMAL_ICON_ADVANCE,
    OVERSHOOT, PathCmd, UPEM, X_HEIGHT,
};
pub use patch::{
    GO_SIDECAR_FILES, PatchedFontArtifact, PatchedGoSuite, PatchedPair, patch_go_suite,
    patch_ttf_pair, render_patched_manifest_toml,
};
pub use scripts::build_extended_scripts;
pub use sfnt::{
    BaseAnchorSpec, FontAuditReport, FontMetadata, FontVerifyMode, GsubChainRule, GsubTables,
    KernPair, MarkAnchorSpec, MarkMarkAnchorSpec, build_ttf, build_ttf_full, build_ttf_with_gsub,
    verify_foundry_ttf, verify_ttf, verify_ttf_with_mode,
};
pub use specimen::render_specimen_html;
pub use svg::{IconWidthMode, compile_ir_icon};
pub use trinity_vectors::{TRINITY_VECTORS, total_trinity_vector_bytes};
pub use ui_icons::{UI_ICON_SPECS, UiIcon, UiIconSpec, total_ui_vector_bytes};
pub use variants::{
    BuiltVariant, BuiltWebSubset, FONT_VARIANTS, FontVariantSpec, WEB_SUBSET_SPECS, WebSubsetSlice,
    WebSubsetSpec, build_all_variants, build_all_web_subsets, build_variant, build_web_subset,
    parse_manifest_hashes, render_manifest_toml, render_manifest_toml_with_spdx,
    render_web_manifest_toml, render_web_manifest_toml_with_spdx,
};

/// Returns `true` for the canonical superset of bidi-override and invisible format scalars (ADR-0034).
#[must_use]
pub const fn is_invisible_format(ch: char) -> bool {
    ir::is_bidi_control(ch)
        || matches!(
            ch,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200D}'
                | '\u{2028}'..='\u{2029}'
                | '\u{2060}'..='\u{2065}'
                | '\u{206A}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

/// Returns `true` for Unicode control characters or any scalar matched by [`is_invisible_format`].
#[must_use]
pub fn is_invisible_or_control(ch: char) -> bool {
    ch.is_control() || is_invisible_format(ch)
}

#[cfg(test)]
mod tests {
    use super::{is_invisible_format, is_invisible_or_control};

    #[test]
    fn adr0034_font_canonical_unicode_predicates() {
        for ch in [
            '\u{00AD}',
            '\u{034F}',
            '\u{061C}',
            '\u{115F}',
            '\u{17B4}',
            '\u{180E}',
            '\u{200B}',
            '\u{2028}',
            '\u{202E}',
            '\u{2060}',
            '\u{206A}',
            '\u{3164}',
            '\u{FEFF}',
            '\u{FFA0}',
            '\u{FFF9}',
            '\u{FFFB}',
            '\u{E0000}',
            '\u{E007F}',
        ] {
            assert!(is_invisible_format(ch), "missing U+{:04X}", ch as u32);
            assert!(is_invisible_or_control(ch), "missing U+{:04X}", ch as u32);
        }
        assert!(is_invisible_or_control('\0'));
        assert!(!is_invisible_or_control('A'));
    }
}
