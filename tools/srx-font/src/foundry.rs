//! SHA-256-pinned permissive foundry font fetcher, pure-Rust empty-glyph subsetter,
//! and desktop/web Nerd Font patcher (`Apache-2.0` Roboto v2.138 + Roboto Mono v3.000).
//!
//! Zero external crates, `#![forbid(unsafe_code)]`, zero `OFL-1.1`, zero font binaries in Git.

use crate::devanagari::build_devanagari;
use crate::latin::{
    FontStyle, FontWeight, GeneratedGlyph, GlyphMetricMode, build_latin_and_symbols,
};
use crate::ligatures::{LigatureSpec, build_coding_ligatures};
use crate::masters::ligatures::build_mono_coding_ligatures_interpolated;
use crate::nerd::build_nerd_font_glyphs;
use crate::outline::{MONO_ADVANCE, UPEM};
use crate::patch::{encode_patched_cmap, encode_simple_glyph_raw, rewrite_patched_name};
use crate::scripts::build_extended_scripts;
use crate::sfnt::{
    FontAuditReport, GsubLigatureRule, GsubTables, assemble_sfnt, encode_gsub_tables,
    parse_cmap_map, parse_sfnt_tables, read_u16, read_u32, table_slice, verify_foundry_ttf,
};
use crate::sha256::sha256_hex;
use crate::svg::IconWidthMode;
use crate::variants::{
    BuiltVariant, BuiltWebSubset, FONT_VARIANTS, WEB_SUBSET_SPECS, WebSubsetSlice,
    build_foundry_scripts_subset,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::Path;
use std::process::Command;

const MAX_FOUNDRY_FILE_BYTES: u64 = 16 * 1024 * 1024;
const SHORT_LOCA_MAX_BYTES: usize = 131_070;

/// Combined SPDX expression for patched foundry outputs (Roboto v2.138 + Roboto Mono v3.000 + Sharbh).
pub const FOUNDRY_SPDX: &str = "Apache-2.0";

/// Foundry `unicode-range` for `Sharbh Nerd Font` Regular `Latin` (Roboto + IAST + math + Box + status).
pub const FOUNDRY_SANS_LATIN_REGULAR_RANGE: &str = "U+0020-007E, U+00A0-017F, U+1E00-1E7F, U+2013-2026, U+20AC, U+2190-2195, U+2212, U+2248, U+2260, U+2264-2265, U+2500-259F, U+2610-27F3";

/// Foundry `unicode-range` for `Sharbh Nerd Font` non-Regular `Latin` (100% native Roboto).
pub const FOUNDRY_SANS_LATIN_CORE_RANGE: &str = "U+0020-007E, U+00A0-017F, U+1E00-1E7F, U+2013-2026, U+20AC, U+2190-2195, U+2212, U+2248, U+2260, U+2264-2265";

/// Foundry `unicode-range` for `Sharbh Mono Nerd Font` Regular `Latin` (Roboto Mono + arrows + math + Box + status).
pub const FOUNDRY_MONO_LATIN_REGULAR_RANGE: &str = "U+0020-007E, U+00A0-00FF, U+015A-015B, U+2013-2026, U+20AC, U+2190-2195, U+2212, U+2248, U+2260, U+2264-2265, U+2500-259F, U+2610-27F3";

/// Foundry `unicode-range` for `Sharbh Mono Nerd Font` non-Regular `Latin` (Roboto Mono + arrows + math).
pub const FOUNDRY_MONO_LATIN_CORE_RANGE: &str = "U+0020-007E, U+00A0-00FF, U+015A-015B, U+2013-2026, U+20AC, U+2190-2195, U+2212, U+2248, U+2260, U+2264-2265";

/// Backwards-compatible alias for [`FOUNDRY_SANS_LATIN_REGULAR_RANGE`].
pub const FOUNDRY_LATIN_UNICODE_RANGE: &str = FOUNDRY_SANS_LATIN_REGULAR_RANGE;

/// Foundry `unicode-range` for `Scripts` slices (Greek + Devanagari + blackboard/math operators).
pub const FOUNDRY_SCRIPTS_UNICODE_RANGE: &str = "U+0391-03C9, U+0900-097F, U+2102, U+2115, U+211A, U+211D, U+2124, U+2200-2211, U+2213-2247, U+2249-225F, U+2261-2263, U+2266-22FF";

/// One pinned permissive upstream foundry font asset verified by SHA-256.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoundryAssetSpec {
    pub filename: &'static str,
    pub spdx: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
}

/// All 10 SHA-256-pinned permissive upstream foundry TTFs (`Apache-2.0`).
pub const FOUNDRY_ASSETS: &[FoundryAssetSpec] = &[
    FoundryAssetSpec {
        filename: "Roboto-Regular.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/roboto-2/ab4876f650a4aeb9b661c83fee47f908c739bb70/src/hinted/Roboto-Regular.ttf",
        sha256: "56a45233d29f11b4dfb86d248e921939d115778f87325e7ae8cc108383d6664d",
    },
    FoundryAssetSpec {
        filename: "Roboto-Medium.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/roboto-2/ab4876f650a4aeb9b661c83fee47f908c739bb70/src/hinted/Roboto-Medium.ttf",
        sha256: "2879a5ecb7fbfa13a7fc3e2cdd7fecbf73aa45e91b541dfdfa2c442eed0aac21",
    },
    FoundryAssetSpec {
        filename: "Roboto-Bold.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/roboto-2/ab4876f650a4aeb9b661c83fee47f908c739bb70/src/hinted/Roboto-Bold.ttf",
        sha256: "61f89f8db49261c2f6106e8dccc35df7b2f7ed909020db40a3fc905e95f99334",
    },
    FoundryAssetSpec {
        filename: "Roboto-Italic.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/roboto-2/ab4876f650a4aeb9b661c83fee47f908c739bb70/src/hinted/Roboto-Italic.ttf",
        sha256: "fa0b17bb4aaac4a1b2ee149dd4ca3b55e97d3077aa6ba9bb02541b316e7c46ce",
    },
    FoundryAssetSpec {
        filename: "Roboto-BoldItalic.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/roboto-2/ab4876f650a4aeb9b661c83fee47f908c739bb70/src/hinted/Roboto-BoldItalic.ttf",
        sha256: "40083ed54338397cf49d2c49f59eddcd963a30fdb301813d4bd3abbb37a13d12",
    },
    FoundryAssetSpec {
        filename: "RobotoMono-Regular.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/RobotoMono/3479a228ba99f69d6e504e7d798a3f8e8239bbe7/fonts/ttf/RobotoMono-Regular.ttf",
        sha256: "7432e74ff02682c6e207be405f00381569ec96aa247d232762fe721ae41b39e2",
    },
    FoundryAssetSpec {
        filename: "RobotoMono-Medium.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/RobotoMono/3479a228ba99f69d6e504e7d798a3f8e8239bbe7/fonts/ttf/RobotoMono-Medium.ttf",
        sha256: "0c4e5c4d4c3c37ca47cb4047ce8821965c8fbe51884d5b0098c79c7afa6e6ab0",
    },
    FoundryAssetSpec {
        filename: "RobotoMono-Bold.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/RobotoMono/3479a228ba99f69d6e504e7d798a3f8e8239bbe7/fonts/ttf/RobotoMono-Bold.ttf",
        sha256: "3c669d2987b72e83a924460900aec74448661d857d4de7076dfd08e931887db1",
    },
    FoundryAssetSpec {
        filename: "RobotoMono-Italic.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/RobotoMono/3479a228ba99f69d6e504e7d798a3f8e8239bbe7/fonts/ttf/RobotoMono-Italic.ttf",
        sha256: "a1c3d85c3e9fd456cca6c79d65701ee549ecdeb628bb4578ff0a9290c6a67453",
    },
    FoundryAssetSpec {
        filename: "RobotoMono-BoldItalic.ttf",
        spdx: "Apache-2.0",
        url: "https://raw.githubusercontent.com/googlefonts/RobotoMono/3479a228ba99f69d6e504e7d798a3f8e8239bbe7/fonts/ttf/RobotoMono-BoldItalic.ttf",
        sha256: "f11c756558506d22b4f1244b03cfe77dd83ddf37fa334915c1f5107ea99002bd",
    },
];

/// Verified in-memory collection of all 10 pinned upstream foundry TTFs.
#[derive(Debug, Clone)]
pub struct FoundryBundle {
    pub files: BTreeMap<&'static str, Vec<u8>>,
}

/// Options controlling [`subset_and_patch_foundry_ttf`].
#[derive(Debug, Clone, Copy)]
pub struct FoundryPatchOpts<'a> {
    /// When `Some(set)`, zeros unkept `glyf` entries in place and prunes `cmap` to `set`.
    /// When `None`, preserves all base glyphs and `cmap` mappings.
    pub keep_codepoints: Option<&'a BTreeSet<u32>>,
    pub new_family: &'a str,
    pub subfamily: &'a str,
    pub weight_override: Option<u16>,
    pub force_fixed_pitch: Option<bool>,
    pub mono_cell: bool,
    pub icon_mode: IconWidthMode,
    /// Preserves `GSUB` when `true` (full desktop fonts); drops `GSUB` when `false` (web subsets).
    pub include_gsub: bool,
}

fn read_regular_bounded(path: &Path) -> Result<Vec<u8>, String> {
    let pre =
        fs::symlink_metadata(path).map_err(|e| format!("Cannot stat {}: {e}", path.display()))?;
    if pre.file_type().is_symlink() || !pre.file_type().is_file() {
        return Err(format!(
            "Refusing symlink or non-regular file {}.",
            path.display()
        ));
    }
    let file = OpenOptions::new()
        .read(true)
        .open(path)
        .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    let meta = file
        .metadata()
        .map_err(|e| format!("Cannot stat opened {}: {e}", path.display()))?;
    if !meta.file_type().is_file() {
        return Err(format!(
            "Opened target {} is not a regular file.",
            path.display()
        ));
    }
    if meta.len() > MAX_FOUNDRY_FILE_BYTES {
        return Err(format!(
            "Foundry font {} exceeds {MAX_FOUNDRY_FILE_BYTES} B limit.",
            path.display()
        ));
    }
    let mut buf = Vec::new();
    file.take(MAX_FOUNDRY_FILE_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    if (buf.len() as u64) > MAX_FOUNDRY_FILE_BYTES {
        return Err(format!(
            "Foundry font {} grew beyond {MAX_FOUNDRY_FILE_BYTES} B limit.",
            path.display()
        ));
    }
    Ok(buf)
}

fn verify_asset_bytes(spec: &FoundryAssetSpec, bytes: &[u8]) -> Result<FontAuditReport, String> {
    let actual_sha = sha256_hex(bytes);
    if actual_sha != spec.sha256 {
        return Err(format!(
            "SHA-256 mismatch for foundry asset `{}` (expected {}, got {actual_sha}).",
            spec.filename, spec.sha256
        ));
    }
    verify_foundry_ttf(bytes)
}

/// Downloads and SHA-256-verifies all 10 pinned foundry fonts into `out_dir`.
///
/// Existing valid files matching their pinned SHA-256 are reused without network access.
///
/// # Errors
/// Returns an error if `curl` fails, SHA-256 mismatches, or SFNT/OFL verification fails.
pub fn fetch_foundry_assets(out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("Cannot create {}: {e}", out_dir.display()))?;
    for spec in FOUNDRY_ASSETS {
        let dst = out_dir.join(spec.filename);
        if dst.is_file()
            && let Ok(existing) = read_regular_bounded(&dst)
            && verify_asset_bytes(spec, &existing).is_ok()
        {
            println!(
                "  cached {:<26} {:>7} B  sha256={}",
                spec.filename,
                existing.len(),
                &spec.sha256[..16]
            );
            continue;
        }
        let tmp = out_dir.join(format!(".{}.tmp.{}", spec.filename, std::process::id()));
        let status = Command::new("curl")
            .args([
                "-fsSL",
                "--retry",
                "3",
                "--retry-delay",
                "2",
                "--max-time",
                "60",
                "-o",
            ])
            .arg(&tmp)
            .arg(spec.url)
            .status()
            .map_err(|e| format!("Failed to invoke curl for `{}`: {e}", spec.filename))?;
        if !status.success() {
            let _ = fs::remove_file(&tmp);
            return Err(format!(
                "curl failed downloading `{}` from {}.",
                spec.filename, spec.url
            ));
        }
        let bytes = match read_regular_bounded(&tmp) {
            Ok(b) => b,
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                return Err(e);
            }
        };
        if let Err(e) = verify_asset_bytes(spec, &bytes) {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
        if let Err(e) = fs::rename(&tmp, &dst) {
            let _ = fs::remove_file(&tmp);
            return Err(format!(
                "Cannot rename {} to {}: {e}",
                tmp.display(),
                dst.display()
            ));
        }
        println!(
            "  fetched {:<25} {:>7} B  sha256={}",
            spec.filename,
            bytes.len(),
            &spec.sha256[..16]
        );
    }
    Ok(())
}

impl FoundryBundle {
    /// Loads and SHA-256-verifies all 10 pinned foundry TTFs from `dir`.
    ///
    /// # Errors
    /// Returns an error if any asset is missing, fails SHA-256 check, or fails SFNT/OFL checks.
    pub fn load_verified(dir: &Path) -> Result<Self, String> {
        let mut files = BTreeMap::new();
        for spec in FOUNDRY_ASSETS {
            let path = dir.join(spec.filename);
            let bytes = read_regular_bounded(&path)?;
            verify_asset_bytes(spec, &bytes)?;
            files.insert(spec.filename, bytes);
        }
        Ok(Self { files })
    }

    fn get(&self, filename: &str) -> Result<&[u8], String> {
        self.files
            .get(filename)
            .map(Vec::as_slice)
            .ok_or_else(|| format!("Missing foundry asset `{filename}` in bundle."))
    }
}

fn codepoints_from_ranges(ranges: &[(u32, u32)]) -> BTreeSet<u32> {
    let mut set = BTreeSet::new();
    for &(lo, hi) in ranges {
        for cp in lo..=hi {
            set.insert(cp);
        }
    }
    set
}

fn sans_latin_core_codepoints() -> BTreeSet<u32> {
    codepoints_from_ranges(&[
        (0x0020, 0x007E),
        (0x00A0, 0x017F),
        (0x1E00, 0x1E7F),
        (0x2013, 0x2026),
        (0x20AC, 0x20AC),
        (0x2190, 0x2195),
        (0x2212, 0x2212),
        (0x2248, 0x2248),
        (0x2260, 0x2260),
        (0x2264, 0x2265),
    ])
}

fn sans_latin_regular_codepoints() -> BTreeSet<u32> {
    let mut set = sans_latin_core_codepoints();
    for cp in (0x2500..=0x259F).chain(0x2610..=0x27F3) {
        set.insert(cp);
    }
    set
}

fn mono_latin_core_codepoints() -> BTreeSet<u32> {
    codepoints_from_ranges(&[
        (0x0020, 0x007E),
        (0x00A0, 0x00FF),
        (0x015A, 0x015B),
        (0x2013, 0x2026),
        (0x20AC, 0x20AC),
        (0x2190, 0x2195),
        (0x2212, 0x2212),
        (0x2248, 0x2248),
        (0x2260, 0x2260),
        (0x2264, 0x2265),
    ])
}

fn mono_latin_regular_codepoints() -> BTreeSet<u32> {
    let mut set = mono_latin_core_codepoints();
    for cp in (0x2500..=0x259F).chain(0x2610..=0x27F3) {
        set.insert(cp);
    }
    set
}

/// Enumerates every Unicode scalar value in [`FOUNDRY_LATIN_UNICODE_RANGE`].
#[must_use]
pub fn foundry_latin_codepoints() -> BTreeSet<u32> {
    sans_latin_regular_codepoints()
}

fn is_box_or_block_cp(cp: u32) -> bool {
    (0x2500..=0x259F).contains(&cp)
}

fn is_pua_cp(cp: u32) -> bool {
    (0xE000..=0xF8FF).contains(&cp)
        || cp >= 0xF0000
        || (0x23FB..=0x23FE).contains(&cp)
        || cp == 0x2B58
}

/// Computes the transitive closure of component GIDs referenced by composite glyphs (`numberOfContours == -1`).
fn collect_composite_closure(
    raw_glyphs: &[Vec<u8>],
    initial_kept: &BTreeSet<u16>,
) -> Result<BTreeSet<u16>, String> {
    let mut kept = initial_kept.clone();
    let mut queue: VecDeque<u16> = initial_kept.iter().copied().collect();
    while let Some(gid) = queue.pop_front() {
        let Some(gs) = raw_glyphs.get(usize::from(gid)) else {
            continue;
        };
        if gs.len() < 10 {
            continue;
        }
        let num_contours = i16::from_be_bytes([gs[0], gs[1]]);
        if num_contours != -1 {
            continue;
        }
        let mut off = 10usize;
        loop {
            if off + 4 > gs.len() {
                return Err(format!("Truncated composite glyph component in GID {gid}."));
            }
            let flags = read_u16(gs, off)?;
            let comp_gid = read_u16(gs, off + 2)?;
            if usize::from(comp_gid) >= raw_glyphs.len() {
                return Err(format!(
                    "Composite glyph GID {gid} references out-of-range component GID {comp_gid}."
                ));
            }
            if kept.insert(comp_gid) {
                queue.push_back(comp_gid);
            }
            off += 4;
            // ARG_1_AND_2_ARE_WORDS (0x0001)
            off += if (flags & 0x0001) != 0 { 4 } else { 2 };
            // Scale transforms: WE_HAVE_A_SCALE / AN_X_AND_Y_SCALE / A_TWO_BY_TWO
            if (flags & 0x0008) != 0 {
                off += 2;
            } else if (flags & 0x0040) != 0 {
                off += 4;
            } else if (flags & 0x0080) != 0 {
                off += 8;
            }
            if off > gs.len() {
                return Err(format!("Composite glyph transform overflow in GID {gid}."));
            }
            // MORE_COMPONENTS (0x0020)
            if (flags & 0x0020) == 0 {
                break;
            }
        }
    }
    Ok(kept)
}

/// Subsets a verified permissive foundry TTF in place (zero GID renumbering) and appends
/// missing fallback or PUA icon glyphs, preserving `GPOS`, `GDEF`, `cvt `, `fpgm`, `prep`, `gasp`.
///
/// # Errors
/// Returns an error if SFNT parsing, composite closure, encoding, or `verify_foundry_ttf` fails.
pub fn subset_and_patch_foundry_ttf(
    base_ttf: &[u8],
    fallback_glyphs: Vec<GeneratedGlyph>,
    opts: FoundryPatchOpts<'_>,
) -> Result<(Vec<u8>, FontAuditReport), String> {
    subset_and_patch_foundry_ttf_with_ligatures(base_ttf, fallback_glyphs, Vec::new(), opts)
}

/// Subsets and patches a foundry TTF while also appending OpenType `GSUB` coding ligatures.
///
/// # Errors
/// Returns an error if SFNT parsing, composite closure, `GSUB` encoding, or verification fails.
pub fn subset_and_patch_foundry_ttf_with_ligatures(
    base_ttf: &[u8],
    fallback_glyphs: Vec<GeneratedGlyph>,
    coding_ligatures: Vec<LigatureSpec>,
    opts: FoundryPatchOpts<'_>,
) -> Result<(Vec<u8>, FontAuditReport), String> {
    let tables = parse_sfnt_tables(base_ttf)?;
    let mut head = table_slice(base_ttf, &tables, b"head")?.to_vec();
    let mut hhea = table_slice(base_ttf, &tables, b"hhea")?.to_vec();
    let mut maxp = table_slice(base_ttf, &tables, b"maxp")?.to_vec();
    let mut os2 = table_slice(base_ttf, &tables, b"OS/2")?.to_vec();
    let base_name = table_slice(base_ttf, &tables, b"name")?;
    let base_cmap = table_slice(base_ttf, &tables, b"cmap")?;
    let base_hmtx = table_slice(base_ttf, &tables, b"hmtx")?;
    let base_loca = table_slice(base_ttf, &tables, b"loca")?;
    let base_glyf = table_slice(base_ttf, &tables, b"glyf")?;
    let post = table_slice(base_ttf, &tables, b"post")?;

    if head.len() < 54 || hhea.len() < 36 || maxp.len() < 6 || post.len() < 16 || os2.len() < 68 {
        return Err("Foundry TTF contains truncated required table.".to_owned());
    }
    let upem = read_u16(&head, 18)?;
    let index_to_loc_fmt = read_u16(&head, 50)?;
    let num_glyphs_orig = usize::from(read_u16(&maxp, 4)?);
    let num_hmetrics_orig = usize::from(read_u16(&hhea, 34)?);
    if num_glyphs_orig == 0 || num_hmetrics_orig == 0 || num_hmetrics_orig > num_glyphs_orig {
        return Err("Invalid foundry TTF glyph or metric counts.".to_owned());
    }

    let mut raw_glyphs: Vec<Vec<u8>> = Vec::with_capacity(num_glyphs_orig + fallback_glyphs.len());
    for gid in 0..num_glyphs_orig {
        let (off0, off1) = if index_to_loc_fmt == 0 {
            (
                usize::from(read_u16(base_loca, gid * 2)?) * 2,
                usize::from(read_u16(base_loca, (gid + 1) * 2)?) * 2,
            )
        } else {
            (
                read_u32(base_loca, gid * 4)? as usize,
                read_u32(base_loca, (gid + 1) * 4)? as usize,
            )
        };
        if off0 > off1 || off1 > base_glyf.len() {
            return Err(format!("Invalid loca range for GID {gid}."));
        }
        raw_glyphs.push(base_glyf[off0..off1].to_vec());
    }

    let last_adv = read_u16(base_hmtx, (num_hmetrics_orig - 1) * 4)?;
    let mut hmtx_entries: Vec<(u16, i16)> =
        Vec::with_capacity(num_glyphs_orig + fallback_glyphs.len());
    for gid in 0..num_glyphs_orig {
        if gid < num_hmetrics_orig {
            let adv = read_u16(base_hmtx, gid * 4)?;
            let lsb = read_u16(base_hmtx, gid * 4 + 2)? as i16;
            hmtx_entries.push((adv, lsb));
        } else {
            let lsb_off = num_hmetrics_orig * 4 + (gid - num_hmetrics_orig) * 2;
            let lsb = read_u16(base_hmtx, lsb_off).unwrap_or(0) as i16;
            hmtx_entries.push((last_adv, lsb));
        }
    }

    let orig_cmap = parse_cmap_map(base_cmap)?;
    let mut new_cmap: BTreeMap<u32, u16> = match opts.keep_codepoints {
        Some(keep) => orig_cmap
            .iter()
            .filter(|(cp, _)| keep.contains(cp))
            .map(|(&cp, &gid)| (cp, gid))
            .collect(),
        None => orig_cmap,
    };

    if opts.keep_codepoints.is_some() {
        let mut initial_kept = BTreeSet::new();
        initial_kept.insert(0u16);
        for &gid in new_cmap.values() {
            if usize::from(gid) < num_glyphs_orig {
                initial_kept.insert(gid);
            }
        }
        let kept_gids = collect_composite_closure(&raw_glyphs, &initial_kept)?;
        for (gid, slot) in raw_glyphs.iter_mut().enumerate() {
            if !kept_gids.contains(&(gid as u16)) {
                slot.clear();
            }
        }
    }

    let cell_adv = if opts.mono_cell {
        new_cmap
            .get(&(b'0' as u32))
            .or_else(|| new_cmap.get(&(b'M' as u32)))
            .and_then(|&gid| hmtx_entries.get(usize::from(gid)).map(|&(a, _)| a))
            .filter(|&a| a > 0)
            .or_else(|| {
                hmtx_entries
                    .iter()
                    .skip(1)
                    .find(|(a, _)| *a > 0)
                    .map(|&(a, _)| a)
            })
            .unwrap_or(upem * 3 / 5)
    } else {
        ((f64::from(upem) * f64::from(crate::outline::NORMAL_ICON_ADVANCE)) / f64::from(UPEM))
            .round() as u16
    };

    let mut max_adv = hmtx_entries
        .iter()
        .map(|(a, _)| *a)
        .max()
        .unwrap_or(cell_adv);
    let mut head_x_min = i16::from_be_bytes([head[36], head[37]]);
    let mut head_y_min = i16::from_be_bytes([head[38], head[39]]);
    let mut head_x_max = i16::from_be_bytes([head[40], head[41]]);
    let mut head_y_max = i16::from_be_bytes([head[42], head[43]]);
    let mut max_points = if maxp.len() >= 8 {
        read_u16(&maxp, 6)?
    } else {
        0
    };
    let mut max_contours = if maxp.len() >= 10 {
        read_u16(&maxp, 8)?
    } else {
        0
    };

    let y_scale = f64::from(upem) / f64::from(UPEM);
    let mono_x_scale = f64::from(cell_adv) / f64::from(MONO_ADVANCE);

    for mut glyph in fallback_glyphs {
        let target_cps: Vec<u32> = glyph
            .codepoints
            .iter()
            .copied()
            .filter(|&cp| {
                let in_scope = opts.keep_codepoints.is_none_or(|k| k.contains(&cp));
                if is_pua_cp(cp) {
                    in_scope || opts.keep_codepoints.is_none()
                } else {
                    in_scope && !new_cmap.contains_key(&cp)
                }
            })
            .collect();
        if target_cps.is_empty() {
            continue;
        }
        let new_gid = u16::try_from(raw_glyphs.len())
            .map_err(|_| "Patched foundry glyph count exceeds u16::MAX.".to_owned())?;
        let any_pua = target_cps.iter().any(|&cp| is_pua_cp(cp));
        let any_box = target_cps.iter().any(|&cp| is_box_or_block_cp(cp));
        let orig_adv = glyph.advance;

        let scaled_adv = if any_box && opts.mono_cell {
            glyph
                .outline
                .scale_and_translate(mono_x_scale, y_scale, 0.0, 0.0);
            cell_adv
        } else if opts.mono_cell && (!any_pua || opts.icon_mode == IconWidthMode::Mono) {
            glyph
                .outline
                .scale_and_translate(y_scale, y_scale, 0.0, 0.0);
            glyph.outline.fit_in_box(
                f64::from(cell_adv) * 0.05,
                0.0,
                f64::from(cell_adv) * 0.95,
                f64::from(upem) * 0.78,
            );
            cell_adv
        } else {
            glyph
                .outline
                .scale_and_translate(y_scale, y_scale, 0.0, 0.0);
            ((f64::from(orig_adv) * y_scale).round() as u16).max(if any_pua {
                cell_adv / 2
            } else {
                1
            })
        };

        let b = glyph.outline.bbox();
        let non_empty = glyph.outline.contours.iter().filter(|c| !c.0.is_empty());
        let contour_count = non_empty.clone().count();
        let point_count: usize = non_empty.map(|c| c.0.len()).sum();
        if contour_count > 0 {
            head_x_min = head_x_min.min(b.x_min);
            head_y_min = head_y_min.min(b.y_min);
            head_x_max = head_x_max.max(b.x_max);
            head_y_max = head_y_max.max(b.y_max);
            max_points = max_points.max(u16::try_from(point_count).unwrap_or(u16::MAX));
            max_contours = max_contours.max(u16::try_from(contour_count).unwrap_or(u16::MAX));
        }
        let encoded = encode_simple_glyph_raw(&glyph.outline)?;
        raw_glyphs.push(encoded);
        hmtx_entries.push((scaled_adv, b.x_min));
        max_adv = max_adv.max(scaled_adv);
        for cp in target_cps {
            new_cmap.insert(cp, new_gid);
        }
    }

    let mut lig_rules: Vec<GsubLigatureRule> = Vec::new();
    for mut lig in coding_ligatures {
        let mut inputs = Vec::with_capacity(lig.sequence.len());
        let mut ok = true;
        for ch in lig.sequence.chars() {
            if let Some(&gid) = new_cmap.get(&(ch as u32)) {
                inputs.push(gid);
            } else {
                ok = false;
                break;
            }
        }
        if !ok || inputs.len() < 2 {
            continue;
        }
        let new_gid = u16::try_from(raw_glyphs.len())
            .map_err(|_| "Patched foundry ligature glyph count exceeds u16::MAX.".to_owned())?;
        lig.glyph
            .outline
            .scale_and_translate(mono_x_scale, y_scale, 0.0, 0.0);
        let lig_adv = cell_adv.saturating_mul(u16::try_from(inputs.len()).unwrap_or(2));
        let b = lig.glyph.outline.bbox();
        let non_empty = lig
            .glyph
            .outline
            .contours
            .iter()
            .filter(|c| !c.0.is_empty());
        let contour_count = non_empty.clone().count();
        let point_count: usize = non_empty.map(|c| c.0.len()).sum();
        if contour_count > 0 {
            head_x_min = head_x_min.min(b.x_min);
            head_y_min = head_y_min.min(b.y_min);
            head_x_max = head_x_max.max(b.x_max);
            head_y_max = head_y_max.max(b.y_max);
            max_points = max_points.max(u16::try_from(point_count).unwrap_or(u16::MAX));
            max_contours = max_contours.max(u16::try_from(contour_count).unwrap_or(u16::MAX));
        }
        let encoded = encode_simple_glyph_raw(&lig.glyph.outline)?;
        raw_glyphs.push(encoded);
        hmtx_entries.push((lig_adv, b.x_min));
        max_adv = max_adv.max(lig_adv);
        lig_rules.push(GsubLigatureRule {
            inputs,
            output: new_gid,
        });
    }

    let mut new_glyf = Vec::new();
    let mut loca_offsets = Vec::with_capacity(raw_glyphs.len() + 1);
    for g in &raw_glyphs {
        loca_offsets.push(new_glyf.len());
        new_glyf.extend_from_slice(g);
        while new_glyf.len() % 4 != 0 {
            new_glyf.push(0);
        }
    }
    loca_offsets.push(new_glyf.len());

    let use_short_loca =
        new_glyf.len() <= SHORT_LOCA_MAX_BYTES && loca_offsets.iter().all(|&off| off % 2 == 0);
    let loca_bytes = if use_short_loca {
        let mut lb = Vec::with_capacity(loca_offsets.len() * 2);
        for off in loca_offsets {
            let word =
                u16::try_from(off / 2).map_err(|_| "Short loca offset overflow.".to_owned())?;
            lb.extend_from_slice(&word.to_be_bytes());
        }
        lb
    } else {
        let mut lb = Vec::with_capacity(loca_offsets.len() * 4);
        for off in loca_offsets {
            let d = u32::try_from(off).map_err(|_| "Long loca offset overflow.".to_owned())?;
            lb.extend_from_slice(&d.to_be_bytes());
        }
        lb
    };

    let mut hmtx_bytes = Vec::with_capacity(hmtx_entries.len() * 4);
    for (adv, lsb) in &hmtx_entries {
        hmtx_bytes.extend_from_slice(&adv.to_be_bytes());
        hmtx_bytes.extend_from_slice(&lsb.to_be_bytes());
    }

    let total_glyphs = u16::try_from(raw_glyphs.len())
        .map_err(|_| "Patched foundry glyph count exceeds u16::MAX.".to_owned())?;
    head[20..28].copy_from_slice(&0i64.to_be_bytes());
    head[28..36].copy_from_slice(&0i64.to_be_bytes());
    head[36..38].copy_from_slice(&head_x_min.to_be_bytes());
    head[38..40].copy_from_slice(&head_y_min.to_be_bytes());
    head[40..42].copy_from_slice(&head_x_max.to_be_bytes());
    head[42..44].copy_from_slice(&head_y_max.to_be_bytes());
    head[50..52].copy_from_slice(&(if use_short_loca { 0u16 } else { 1u16 }).to_be_bytes());
    hhea[10..12].copy_from_slice(&max_adv.to_be_bytes());
    hhea[34..36].copy_from_slice(&total_glyphs.to_be_bytes());
    maxp[4..6].copy_from_slice(&total_glyphs.to_be_bytes());
    if maxp.len() >= 10 {
        maxp[6..8].copy_from_slice(&max_points.to_be_bytes());
        maxp[8..10].copy_from_slice(&max_contours.to_be_bytes());
    }
    if let Some(w) = opts.weight_override {
        os2[4..6].copy_from_slice(&w.to_be_bytes());
    }
    if let (Some(&first_cp), Some(&last_cp)) = (
        new_cmap.keys().next(),
        new_cmap.keys().rfind(|&&cp| cp <= 0xFFFF),
    ) {
        let first_u16 = u16::try_from(first_cp.min(0xFFFF)).unwrap_or(0);
        let last_u16 = u16::try_from(last_cp.min(0xFFFF)).unwrap_or(0xFFFF);
        os2[64..66].copy_from_slice(&first_u16.to_be_bytes());
        os2[66..68].copy_from_slice(&last_u16.to_be_bytes());
    }

    let orig_fixed = read_u32(post, 12).unwrap_or(0);
    let fixed_pitch = opts.force_fixed_pitch.map_or(orig_fixed, u32::from);
    let mut new_post = vec![0u8; 32];
    new_post[0..4].copy_from_slice(&0x0003_0000u32.to_be_bytes());
    new_post[4..12].copy_from_slice(&post[4..12]);
    new_post[12..16].copy_from_slice(&fixed_pitch.to_be_bytes());

    let new_cmap_bytes = encode_patched_cmap(&new_cmap)?;
    let new_name_bytes = rewrite_patched_name(base_name, opts.new_family, opts.subfamily)?;

    let mut out_tables: Vec<([u8; 4], Vec<u8>)> = vec![
        (*b"OS/2", os2),
        (*b"cmap", new_cmap_bytes),
        (*b"glyf", new_glyf),
        (*b"head", head),
        (*b"hhea", hhea),
        (*b"hmtx", hmtx_bytes),
        (*b"loca", loca_bytes),
        (*b"maxp", maxp),
        (*b"name", new_name_bytes),
        (*b"post", new_post),
    ];
    for tag in [
        *b"GDEF", *b"GPOS", *b"kern", *b"cvt ", *b"fpgm", *b"prep", *b"gasp",
    ] {
        if let Ok(slice) = table_slice(base_ttf, &tables, &tag) {
            out_tables.push((tag, slice.to_vec()));
        }
    }
    if !lig_rules.is_empty() {
        let gsub_bytes = encode_gsub_tables(GsubTables {
            coding: &lig_rules,
            deva_akhn: &[],
            deva_rphf: &[],
            deva_blwf: &[],
            deva_half: &[],
            deva_vatu: &[],
            deva_cjct: &[],
            deva_pres: &[],
        })?;
        out_tables.push((*b"GSUB", gsub_bytes));
    } else if opts.include_gsub
        && let Ok(slice) = table_slice(base_ttf, &tables, b"GSUB")
    {
        out_tables.push((*b"GSUB", slice.to_vec()));
    }

    let out_bytes = assemble_sfnt(&mut out_tables);
    let audit = verify_foundry_ttf(&out_bytes)?;
    Ok((out_bytes, audit))
}

fn select_foundry_source<'a>(
    bundle: &'a FoundryBundle,
    family: &str,
    weight: FontWeight,
    style: FontStyle,
    weight_override: Option<u16>,
) -> Result<&'a [u8], String> {
    let is_sans = family == "Sharbh Nerd Font";
    let asset = if is_sans {
        match (style, weight, weight_override) {
            (FontStyle::Upright, _, Some(500)) => "Roboto-Medium.ttf",
            (FontStyle::Upright, FontWeight::Regular, _) => "Roboto-Regular.ttf",
            (FontStyle::Upright, FontWeight::Bold, _) => "Roboto-Bold.ttf",
            (FontStyle::Italic, FontWeight::Regular, _) => "Roboto-Italic.ttf",
            (FontStyle::Italic, FontWeight::Bold, _) => "Roboto-BoldItalic.ttf",
        }
    } else {
        match (style, weight, weight_override) {
            (FontStyle::Upright, _, Some(500)) => "RobotoMono-Medium.ttf",
            (FontStyle::Upright, FontWeight::Regular, _) => "RobotoMono-Regular.ttf",
            (FontStyle::Upright, FontWeight::Bold, _) => "RobotoMono-Bold.ttf",
            (FontStyle::Italic, FontWeight::Regular, _) => "RobotoMono-Italic.ttf",
            (FontStyle::Italic, FontWeight::Bold, _) => "RobotoMono-BoldItalic.ttf",
        }
    };
    bundle.get(asset)
}

/// Builds all 23 canonical webfont subsets using patched Roboto v2.138 + Roboto Mono v3.000 for `Latin`,
/// clean-room Devanagari + math for `Scripts`, and clean-room `Symbols` for Nerd/Trinity icons.
///
/// # Errors
/// Returns an error if any foundry font fails verification or subset generation fails.
pub fn build_all_web_subsets_with_foundry(
    foundry_dir: &Path,
) -> Result<Vec<BuiltWebSubset>, String> {
    let bundle = FoundryBundle::load_verified(foundry_dir)?;
    let sans_reg_keep = sans_latin_regular_codepoints();
    let sans_core_keep = sans_latin_core_codepoints();
    let mono_reg_keep = mono_latin_regular_codepoints();
    let mono_core_keep = mono_latin_core_codepoints();
    let mut out = Vec::with_capacity(WEB_SUBSET_SPECS.len());

    for &spec in WEB_SUBSET_SPECS {
        let variant = *FONT_VARIANTS
            .iter()
            .find(|v| v.filename == spec.variant_filename)
            .ok_or_else(|| format!("Unknown parent font variant `{}`.", spec.variant_filename))?;

        match spec.slice {
            WebSubsetSlice::Latin => {
                let base_ttf = select_foundry_source(
                    &bundle,
                    variant.family,
                    variant.weight,
                    variant.style,
                    spec.weight_override,
                )?;
                let is_sans = variant.family == "Sharbh Nerd Font";
                let is_base_regular = variant.weight == FontWeight::Regular
                    && variant.style == FontStyle::Upright
                    && spec.weight_override.is_none();
                let (keep, unicode_range, fallback) = match (is_sans, is_base_regular) {
                    (true, true) => (
                        &sans_reg_keep,
                        FOUNDRY_SANS_LATIN_REGULAR_RANGE,
                        build_latin_and_symbols(variant.weight, variant.style, variant.metric_mode),
                    ),
                    (true, false) => (&sans_core_keep, FOUNDRY_SANS_LATIN_CORE_RANGE, Vec::new()),
                    (false, true) => (
                        &mono_reg_keep,
                        FOUNDRY_MONO_LATIN_REGULAR_RANGE,
                        build_latin_and_symbols(variant.weight, variant.style, variant.metric_mode),
                    ),
                    (false, false) => (
                        &mono_core_keep,
                        FOUNDRY_MONO_LATIN_CORE_RANGE,
                        build_latin_and_symbols(variant.weight, variant.style, variant.metric_mode),
                    ),
                };
                let subfamily = if spec.weight_override == Some(500) && !variant.style.is_italic() {
                    "Medium"
                } else {
                    variant.style.subfamily(variant.weight)
                };
                let ligatures = if !is_sans && variant.include_ligatures {
                    if spec.weight_override == Some(500) {
                        build_mono_coding_ligatures_interpolated(1.0 / 3.0, variant.style)?
                    } else {
                        build_coding_ligatures(variant.weight, variant.style)
                    }
                } else {
                    Vec::new()
                };
                let (bytes, audit) = subset_and_patch_foundry_ttf_with_ligatures(
                    base_ttf,
                    fallback,
                    ligatures,
                    FoundryPatchOpts {
                        keep_codepoints: Some(keep),
                        new_family: variant.family,
                        subfamily,
                        weight_override: spec.weight_override,
                        force_fixed_pitch: Some(variant.is_fixed_pitch),
                        mono_cell: variant.metric_mode == GlyphMetricMode::Mono,
                        icon_mode: variant.icon_mode,
                        include_gsub: false,
                    },
                )?;
                out.push(BuiltWebSubset {
                    spec,
                    variant,
                    unicode_range,
                    bytes,
                    audit,
                });
            }
            WebSubsetSlice::Scripts => {
                out.push(build_foundry_scripts_subset(
                    spec,
                    FOUNDRY_SCRIPTS_UNICODE_RANGE,
                )?);
            }
            WebSubsetSlice::Symbols => {
                out.push(crate::variants::build_web_subset(spec)?);
            }
        }
    }
    Ok(out)
}

/// Builds all 14 canonical desktop `.ttf` binaries backed by full hinted Roboto v2.138 & Roboto Mono v3.000,
/// patched with missing BMP symbols, clean-room Devanagari, Sharbh Trinity, and Nerd Font v3 PUA.
///
/// # Errors
/// Returns an error if any foundry font fails verification or patching fails.
pub fn build_all_variants_with_foundry(foundry_dir: &Path) -> Result<Vec<BuiltVariant>, String> {
    let bundle = FoundryBundle::load_verified(foundry_dir)?;
    let mut out = Vec::with_capacity(FONT_VARIANTS.len());

    for &spec in FONT_VARIANTS {
        if !spec.include_latin {
            // Symbols-only fallback fonts stay pure clean-room Apache-2.0.
            out.push(crate::variants::build_variant(spec)?);
            continue;
        }
        let base_ttf = select_foundry_source(&bundle, spec.family, spec.weight, spec.style, None)?;
        let mut extras = build_latin_and_symbols(spec.weight, spec.style, spec.metric_mode);
        extras.extend(build_extended_scripts(
            spec.weight,
            spec.style,
            spec.metric_mode,
        ));
        extras.extend(build_devanagari(spec.weight, spec.style, spec.metric_mode));
        extras.extend(build_nerd_font_glyphs(spec.weight, spec.icon_mode));

        let ligatures = if spec.include_ligatures {
            build_coding_ligatures(spec.weight, spec.style)
        } else {
            Vec::new()
        };
        let subfamily = spec.style.subfamily(spec.weight);
        let (bytes, audit) = subset_and_patch_foundry_ttf_with_ligatures(
            base_ttf,
            extras,
            ligatures,
            FoundryPatchOpts {
                keep_codepoints: None,
                new_family: spec.family,
                subfamily,
                weight_override: None,
                force_fixed_pitch: Some(spec.is_fixed_pitch),
                mono_cell: spec.metric_mode == GlyphMetricMode::Mono,
                icon_mode: spec.icon_mode,
                include_gsub: true,
            },
        )?;
        out.push(BuiltVariant { spec, bytes, audit });
    }
    Ok(out)
}
