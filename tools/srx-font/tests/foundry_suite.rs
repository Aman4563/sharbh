//! Integration tests for foundry SFNT verification, hinting pass-through, and composite closure.

use srx_font::sfnt::{
    FontMetadata, assemble_sfnt, build_ttf, parse_cmap_map, parse_sfnt_tables, read_u16, read_u32,
    table_slice,
};
use srx_font::{
    FontWeight, FoundryPatchOpts, IconWidthMode, latin, patch_ttf_pair,
    subset_and_patch_foundry_ttf, verify_foundry_ttf,
};
use std::collections::BTreeSet;

fn make_base_ttf(ofl: bool) -> Result<Vec<u8>, String> {
    let glyph_a = latin::build_latin_and_symbols(
        FontWeight::Regular,
        srx_font::FontStyle::Upright,
        srx_font::GlyphMetricMode::Mono,
    )
    .into_iter()
    .find(|g| g.codepoints.contains(&(b'A' as u32)))
    .ok_or_else(|| "missing glyph A".to_owned())?;
    let glyphs = vec![latin::build_notdef(FontWeight::Regular), glyph_a];
    let meta = FontMetadata {
        family: "Foundry Test".to_owned(),
        subfamily: "Regular".to_owned(),
        full_name: "Foundry Test Regular".to_owned(),
        postscript_name: "FoundryTest-Regular".to_owned(),
        unique_id: "1;TEST;FoundryTest-Regular".to_owned(),
        version_str: "Version 1.0".to_owned(),
        weight_class: 400,
        is_italic: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
        copyright: "Copyright Test".to_owned(),
        manufacturer: "Test".to_owned(),
        designer: "Test".to_owned(),
        description: "Test".to_owned(),
        vendor_url: "https://example.com".to_owned(),
        license_desc: if ofl {
            "SIL Open Font License 1.1".to_owned()
        } else {
            "BSD-3-Clause".to_owned()
        },
        license_url: "https://opensource.org/licenses/BSD-3-Clause".to_owned(),
    };
    build_ttf(&meta, &glyphs, &[], &[])
}

#[test]
fn foundry_verify_accepts_real_metrics_and_rejects_ofl() -> Result<(), String> {
    let base = make_base_ttf(false)?;
    let t = parse_sfnt_tables(&base)?;
    let mut os2 = table_slice(&base, &t, b"OS/2")?.to_vec();
    os2[74..76].copy_from_slice(&2100u16.to_be_bytes());
    let mut out = Vec::new();
    for k in t.keys() {
        if matches!(k, b"gasp" | b"cvt " | b"fpgm" | b"prep" | b"GDEF") {
            continue;
        }
        let v = if k == b"OS/2" {
            os2.clone()
        } else {
            table_slice(&base, &t, k)?.to_vec()
        };
        out.push((*k, v));
    }
    out.push((*b"gasp", vec![0, 1, 0, 2, 0, 8, 0, 10, 0xFF, 0xFF, 0, 15]));
    out.push((*b"cvt ", vec![0, 40, 0, 80]));
    out.push((*b"fpgm", vec![0xB0, 0, 0x2C, 0x2D]));
    out.push((*b"prep", vec![0xB8, 1, 0xFF, 0x85]));
    out.push((
        *b"GDEF",
        vec![0, 1, 0, 2, 0, 12, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1],
    ));
    let foundry = assemble_sfnt(&mut out);
    let audit = verify_foundry_ttf(&foundry)?;
    assert!(audit.has_gdef && audit.has_hinting);

    let ofl = make_base_ttf(true)?;
    assert!(verify_foundry_ttf(&ofl).is_err());

    let mut base_with_gdef = Vec::new();
    for k in t.keys() {
        if *k == *b"GDEF" {
            continue;
        }
        base_with_gdef.push((*k, table_slice(&base, &t, k)?.to_vec()));
    }
    base_with_gdef.push((
        *b"GDEF",
        vec![
            0, 1, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 0, 1,
        ],
    ));
    let clean_gdef = assemble_sfnt(&mut base_with_gdef);
    let pair = patch_ttf_pair(&clean_gdef, true)?;
    let pt = parse_sfnt_tables(&pair.normal_bytes)?;
    for tag in [*b"GDEF", *b"gasp", *b"cvt ", *b"fpgm", *b"prep"] {
        assert!(pt.contains_key(&tag), "missing {tag:?}");
    }
    Ok(())
}

#[test]
fn subsetter_keeps_composite_component_and_hinting_tables() -> Result<(), String> {
    let base = make_base_ttf(false)?;
    let t = parse_sfnt_tables(&base)?;
    let mut head = table_slice(&base, &t, b"head")?.to_vec();
    let mut hhea = table_slice(&base, &t, b"hhea")?.to_vec();
    let mut maxp = table_slice(&base, &t, b"maxp")?.to_vec();
    let mut hmtx = table_slice(&base, &t, b"hmtx")?.to_vec();
    let loca = table_slice(&base, &t, b"loca")?;
    let glyf = table_slice(&base, &t, b"glyf")?;
    let cmap_map = parse_cmap_map(table_slice(&base, &t, b"cmap")?)?;
    let a_gid = *cmap_map
        .get(&(b'A' as u32))
        .ok_or_else(|| "missing A gid".to_owned())?;
    let fmt = read_u16(&head, 50)?;
    let n = usize::from(read_u16(&maxp, 4)?);
    let mut raw = Vec::with_capacity(n + 1);
    for g in 0..n {
        let (o0, o1) = if fmt == 0 {
            (
                usize::from(read_u16(loca, g * 2)?) * 2,
                usize::from(read_u16(loca, g * 2 + 2)?) * 2,
            )
        } else {
            (
                read_u32(loca, g * 4)? as usize,
                read_u32(loca, g * 4 + 4)? as usize,
            )
        };
        raw.push(glyf[o0..o1].to_vec());
    }
    let mut comp = vec![0xFF, 0xFF, 0, 0, 0, 0, 1, 0, 2, 0, 0, 0x02];
    comp.extend_from_slice(&a_gid.to_be_bytes());
    comp.extend_from_slice(&[0, 0]);
    let comp_gid = raw.len() as u16;
    raw.push(comp);
    let mut ng = Vec::new();
    let mut nl = Vec::new();
    for g in &raw {
        nl.extend_from_slice(&(ng.len() as u32).to_be_bytes());
        ng.extend_from_slice(g);
        while ng.len() % 4 != 0 {
            ng.push(0);
        }
    }
    nl.extend_from_slice(&(ng.len() as u32).to_be_bytes());
    let mut nlb = Vec::new();
    for off in nl {
        nlb.extend_from_slice(&off.to_be_bytes());
    }
    hmtx.extend_from_slice(&[0x04, 0xB0, 0, 0]);
    let tg = raw.len() as u16;
    head[50..52].copy_from_slice(&1u16.to_be_bytes());
    hhea[34..36].copy_from_slice(&tg.to_be_bytes());
    maxp[4..6].copy_from_slice(&tg.to_be_bytes());
    let segs: [(u16, u16, i16); 3] = [
        (0x0041, 0x0041, a_gid as i16 - 0x0041),
        (0x00C0, 0x00C0, comp_gid as i16 - 0x00C0),
        (0xFFFF, 0xFFFF, 1),
    ];
    let mut cmap = vec![
        0, 0, 0, 1, 0, 3, 0, 1, 0, 0, 0, 12, 0, 4, 0, 40, 0, 0, 0, 6, 0, 4, 0, 1, 0, 2,
    ];
    for s in segs {
        cmap.extend_from_slice(&s.1.to_be_bytes());
    }
    cmap.extend_from_slice(&[0, 0]);
    for s in segs {
        cmap.extend_from_slice(&s.0.to_be_bytes());
    }
    for s in segs {
        cmap.extend_from_slice(&s.2.to_be_bytes());
    }
    cmap.extend_from_slice(&[0, 0, 0, 0, 0, 0]);

    let cvt = vec![0u8, 40, 0, 80];
    let mut tables = vec![
        (*b"OS/2", table_slice(&base, &t, b"OS/2")?.to_vec()),
        (*b"cmap", cmap),
        (*b"cvt ", cvt.clone()),
        (*b"glyf", ng),
        (*b"head", head),
        (*b"hhea", hhea),
        (*b"hmtx", hmtx),
        (*b"loca", nlb),
        (*b"maxp", maxp),
        (*b"name", table_slice(&base, &t, b"name")?.to_vec()),
        (*b"post", table_slice(&base, &t, b"post")?.to_vec()),
    ];
    let fttf = assemble_sfnt(&mut tables);
    let keep = BTreeSet::from([0x00C0u32]);
    let (sub, audit) = subset_and_patch_foundry_ttf(
        &fttf,
        Vec::new(),
        FoundryPatchOpts {
            keep_codepoints: Some(&keep),
            new_family: "Sharbh Foundry Test",
            subfamily: "Regular",
            weight_override: Some(500),
            force_fixed_pitch: Some(false),
            mono_cell: false,
            icon_mode: IconWidthMode::Normal,
            include_gsub: false,
        },
    )?;
    assert_eq!(audit.weight_class, 500);
    let st = parse_sfnt_tables(&sub)?;
    assert_eq!(table_slice(&sub, &st, b"cvt ")?, cvt);
    let sh = table_slice(&sub, &st, b"head")?;
    let sl = table_slice(&sub, &st, b"loca")?;
    let sf = read_u16(sh, 50)?;
    let glen = |g: usize| -> Result<usize, String> {
        if sf == 0 {
            Ok((usize::from(read_u16(sl, g * 2 + 2)?) - usize::from(read_u16(sl, g * 2)?)) * 2)
        } else {
            Ok((read_u32(sl, g * 4 + 4)? - read_u32(sl, g * 4)?) as usize)
        }
    };
    assert!(glen(usize::from(a_gid))? > 0 && glen(usize::from(comp_gid))? > 0);
    Ok(())
}

#[test]
fn foundry_mono_emits_gsub_coding_ligatures_and_sans_has_box_drawing() -> Result<(), String> {
    assert!(srx_font::FOUNDRY_SANS_LATIN_REGULAR_RANGE.contains("U+2500-259F"));

    let glyphs: Vec<_> = std::iter::once(latin::build_notdef(FontWeight::Regular))
        .chain(
            latin::build_latin_and_symbols(
                FontWeight::Regular,
                srx_font::FontStyle::Upright,
                srx_font::GlyphMetricMode::Mono,
            )
            .into_iter()
            .filter(|g| {
                g.codepoints
                    .iter()
                    .any(|&cp| cp == b'-' as u32 || cp == b'>' as u32)
            }),
        )
        .collect();
    let meta = FontMetadata {
        family: "Go Mono Test".to_owned(),
        subfamily: "Regular".to_owned(),
        full_name: "Go Mono Test Regular".to_owned(),
        postscript_name: "GoMonoTest-Regular".to_owned(),
        unique_id: "1;TEST;GoMonoTest-Regular".to_owned(),
        version_str: "Version 1.0".to_owned(),
        weight_class: 400,
        is_italic: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
        copyright: "Copyright Test".to_owned(),
        manufacturer: "Test".to_owned(),
        designer: "Test".to_owned(),
        description: "Test".to_owned(),
        vendor_url: "https://example.com".to_owned(),
        license_desc: "BSD-3-Clause".to_owned(),
        license_url: "https://opensource.org/licenses/BSD-3-Clause".to_owned(),
    };
    let base = build_ttf(&meta, &glyphs, &[], &[])?;
    let ligs = srx_font::ligatures::build_coding_ligatures(
        FontWeight::Regular,
        srx_font::FontStyle::Upright,
    );
    let (_bytes, audit) = srx_font::subset_and_patch_foundry_ttf_with_ligatures(
        &base,
        Vec::new(),
        ligs,
        FoundryPatchOpts {
            keep_codepoints: None,
            new_family: "Sharbh Mono Nerd Font",
            subfamily: "Regular",
            weight_override: None,
            force_fixed_pitch: Some(false),
            mono_cell: true,
            icon_mode: IconWidthMode::Normal,
            include_gsub: false,
        },
    )?;
    assert!(audit.has_gsub, "Go Mono must emit GSUB table");
    assert!(audit.gsub_lookup_count >= 1);
    assert!(audit.gsub_features.iter().any(|f| f == "calt"));
    assert!(audit.gsub_features.iter().any(|f| f == "liga"));
    Ok(())
}

#[test]
fn foundry_latin_owns_common_math_operators_without_scripts_overlap() {
    for range in [
        srx_font::FOUNDRY_SANS_LATIN_REGULAR_RANGE,
        srx_font::FOUNDRY_SANS_LATIN_CORE_RANGE,
        srx_font::FOUNDRY_MONO_LATIN_REGULAR_RANGE,
        srx_font::FOUNDRY_MONO_LATIN_CORE_RANGE,
    ] {
        assert!(
            range.contains("U+2212, U+2248, U+2260, U+2264-2265"),
            "missing common math operators in {range}"
        );
    }
    let scripts = srx_font::FOUNDRY_SCRIPTS_UNICODE_RANGE;
    for excluded in [
        "U+2200-22FF",
        "U+2212",
        "U+2248",
        "U+2260",
        "U+2264",
        "U+2265",
    ] {
        assert!(
            !scripts.contains(excluded),
            "FOUNDRY_SCRIPTS_UNICODE_RANGE must exclude {excluded}: {scripts}"
        );
    }
    assert!(scripts.contains("U+2200-2211, U+2213-2247, U+2249-225F, U+2261-2263, U+2266-22FF"));
}

#[test]
fn foundry_assets_use_pure_apache2_roboto_and_roboto_mono() {
    assert_eq!(srx_font::FOUNDRY_SPDX, "Apache-2.0");
    assert_eq!(srx_font::FOUNDRY_ASSETS.len(), 10);
    assert!(
        srx_font::FOUNDRY_ASSETS
            .iter()
            .all(|spec| spec.spdx == "Apache-2.0")
    );
    assert!(
        srx_font::FOUNDRY_ASSETS
            .iter()
            .any(|spec| spec.filename == "RobotoMono-Medium.ttf")
    );
    assert!(
        !srx_font::FOUNDRY_ASSETS
            .iter()
            .any(|spec| spec.filename.starts_with("Go-Mono"))
    );
}
