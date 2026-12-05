use super::{Header, IMMORTAL};

#[test]
fn a_header_takes_8_bytes() {
    assert_eq!(size_of::<Header>(), 8);
}

#[test]
fn an_object_is_freed_when_its_last_reference_ends() {
    let mut header = Header::new(7);
    assert_eq!(header.kind, 7);
    assert!(header.release());
    let mut shared = Header { count: 2, kind: 7 };
    assert!(!shared.release());
    assert!(shared.release());
}

#[test]
fn an_immortal_object_is_never_freed() {
    let mut header = Header {
        count: IMMORTAL,
        kind: 2,
    };
    assert!(!header.release());
    assert_eq!(header.count, IMMORTAL);
}
