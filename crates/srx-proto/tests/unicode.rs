use srx_proto::{is_bidi_override, is_invisible_format, is_invisible_or_control};

#[test]
fn canonical_superset_blocks_all_required_scalars() {
    let bidi = [
        '\u{061C}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{202E}', '\u{2066}', '\u{2069}',
    ];
    for ch in bidi {
        assert!(is_bidi_override(ch), "expected bidi: U+{:04X}", ch as u32);
        assert!(
            is_invisible_format(ch),
            "expected invisible: U+{:04X}",
            ch as u32
        );
        assert!(
            is_invisible_or_control(ch),
            "expected invisible/control: U+{:04X}",
            ch as u32
        );
    }

    let invisible = [
        '\u{00AD}',
        '\u{034F}',
        '\u{0600}',
        '\u{0605}',
        '\u{061C}',
        '\u{06DD}',
        '\u{070F}',
        '\u{0890}',
        '\u{0891}',
        '\u{08E2}',
        '\u{115F}',
        '\u{1160}',
        '\u{17B4}',
        '\u{17B5}',
        '\u{180B}',
        '\u{180D}',
        '\u{180E}',
        '\u{200B}',
        '\u{200D}',
        '\u{200E}',
        '\u{200F}',
        '\u{2028}',
        '\u{2029}',
        '\u{202A}',
        '\u{202E}',
        '\u{2060}',
        '\u{2065}',
        '\u{2066}',
        '\u{2069}',
        '\u{206A}',
        '\u{206F}',
        '\u{3164}',
        '\u{FEFF}',
        '\u{FFA0}',
        '\u{FFF9}',
        '\u{FFFB}',
        '\u{1BCA0}',
        '\u{1BCA3}',
        '\u{1D173}',
        '\u{1D17A}',
        '\u{E0000}',
        '\u{E0020}',
        '\u{E007F}',
    ];
    for ch in invisible {
        assert!(
            is_invisible_format(ch),
            "expected invisible format: U+{:04X}",
            ch as u32
        );
        assert!(
            is_invisible_or_control(ch),
            "expected invisible or control: U+{:04X}",
            ch as u32
        );
    }

    for ctrl in ['\0', '\x07', '\n', '\r', '\x1b', '\x7f'] {
        assert!(
            is_invisible_or_control(ctrl),
            "expected control: U+{:04X}",
            ctrl as u32
        );
    }

    for ok in ['a', 'Z', '0', ' ', '/', '.', '-', '_', '₹', 'क'] {
        assert!(!is_bidi_override(ok), "unexpected bidi: {ok:?}");
        assert!(!is_invisible_format(ok), "unexpected invisible: {ok:?}");
        assert!(
            !is_invisible_or_control(ok),
            "unexpected invisible/control: {ok:?}"
        );
    }
}
