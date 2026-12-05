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
fn a_retained_object_outlives_one_release_and_a_count_saturates_at_immortal() {
    let mut header = Header::new(1);
    header.retain();
    assert!(!header.release());
    assert!(header.release());
    let mut busy = Header {
        count: IMMORTAL - 1,
        kind: 1,
    };
    busy.retain();
    busy.retain();
    assert_eq!(busy.count, IMMORTAL);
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
