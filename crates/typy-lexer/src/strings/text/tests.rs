use super::Text;

fn text_of(code_points: &[u32]) -> Text {
    let mut text = Text::default();
    for &code_point in code_points {
        text.push(code_point);
    }
    text
}

#[test]
fn code_points_of_every_width_come_back_as_they_went_in() {
    let code_points = [
        0x41, 0x7F, 0x80, 0xE9, 0x7FF, 0x800, 0x20AC, 0xFFFF, 0x1_0000, 0x1_F600, 0x10_FFFF,
    ];
    let text = text_of(&code_points);
    assert_eq!(text.code_points().collect::<Vec<_>>(), code_points);
    assert_eq!(text.len(), code_points.len());
    let expected: String = code_points
        .iter()
        .filter_map(|&code_point| char::from_u32(code_point))
        .collect();
    assert_eq!(text.as_str(), Some(expected.as_str()));
}

#[test]
fn a_surrogate_pair_stays_two_code_points() {
    let pair = text_of(&[0xD83D, 0xDE00]);
    assert_eq!(pair.len(), 2);
    assert_eq!(pair.as_bytes(), [0xED, 0xA0, 0xBD, 0xED, 0xB8, 0x80]);
    assert_eq!(pair.as_str(), None);
    assert_ne!(pair, Text::from("\u{1F600}"));
    assert_eq!(pair.code_points().collect::<Vec<_>>(), [0xD83D, 0xDE00]);
}

#[test]
fn text_from_a_str_is_its_utf_8() {
    let text = Text::from("caf\u{e9}!");
    assert_eq!(text.as_str(), Some("caf\u{e9}!"));
    assert_eq!(text.len(), 5);
    assert!(!text.is_empty());
    assert!(Text::default().is_empty());
}

#[test]
fn debug_shows_the_text_quoted_and_a_surrogate_escaped() {
    assert_eq!(
        format!("{:?}", text_of(&[0x61, 0x22, 0xD800])),
        "Text(\"a\\\"\\u{d800}\")"
    );
}

#[test]
fn appended_surrogates_stay_two_code_points() {
    let mut text = text_of(&[0x61, 0xD83D]);
    text.append(&text_of(&[0xDE00, 0x62]));
    assert_eq!(
        text.code_points().collect::<Vec<_>>(),
        [0x61, 0xD83D, 0xDE00, 0x62]
    );
    assert_eq!(text.as_str(), None);
}

/// Each text, by its code points, with the `repr` CPython 3.15 gives it.
const REPRS: [(&[u32], &str); 20] = [
    (&[], "''"),
    (&[0x61], "'a'"),
    (&[0x69, 0x74, 0x27, 0x73], "\"it's\""),
    (
        &[0x73, 0x61, 0x79, 0x20, 0x22, 0x68, 0x69, 0x22],
        "'say \"hi\"'",
    ),
    (
        &[
            0x62, 0x6f, 0x74, 0x68, 0x20, 0x27, 0x20, 0x61, 0x6e, 0x64, 0x20, 0x22,
        ],
        "'both \\' and \"'",
    ),
    (
        &[0x62, 0x61, 0x63, 0x6b, 0x5c, 0x73, 0x6c, 0x61, 0x73, 0x68],
        "'back\\\\slash'",
    ),
    (
        &[
            0x74, 0x61, 0x62, 0x9, 0x6e, 0x65, 0x77, 0xa, 0x72, 0x65, 0x74, 0xd,
        ],
        "'tab\\tnew\\nret\\r'",
    ),
    (&[0x0, 0x1f, 0x7f], "'\\x00\\x1f\\x7f'"),
    (&[0x80, 0xa0, 0xad, 0xff], "'\\x80\\xa0\\xad\u{ff}'"),
    (&[0x63, 0x61, 0x66, 0xe9], "'caf\u{e9}'"),
    (&[0x200b, 0x2028, 0x3000], "'\\u200b\\u2028\\u3000'"),
    (&[0x4e2d, 0x6587], "'\u{4e2d}\u{6587}'"),
    (&[0x1_f600], "'\u{1f600}'"),
    (&[0xe_0001], "'\\U000e0001'"),
    (&[0xd800], "'\\ud800'"),
    (&[0x61, 0xdfff, 0x62], "'a\\udfffb'"),
    (&[0xffff, 0x10_ffff], "'\\uffff\\U0010ffff'"),
    (&[0x378], "'\\u0378'"),
    (&[0xa0, 0x78], "'\\xa0x'"),
    (&[0x27, 0x22, 0x27], "'\\'\"\\''"),
];

#[test]
fn a_text_is_written_as_cpython_s_repr_writes_it() {
    for (code_points, expected) in REPRS {
        assert_eq!(text_of(code_points).repr(), expected, "{code_points:x?}");
    }
}
