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
