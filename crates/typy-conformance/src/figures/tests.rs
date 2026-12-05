use super::Figures;

/// Returns the figures of `pairs`.
fn figures(pairs: &[(&str, u64)]) -> Figures {
    let mut figures = Figures::default();
    for &(name, value) in pairs {
        figures.insert(name, value);
    }
    figures
}

#[test]
fn figures_are_written_one_a_line_in_order_and_read_back() {
    let recorded = figures(&[("release size", 33936), ("allocations", 0)]);
    let text = recorded.text();
    assert_eq!(
        text,
        "# Recorded by `make -C crates/typy-conformance record`.\nallocations 0\nrelease size 33936\n"
    );
    assert_eq!(Figures::parse(&text), Ok(recorded));
    assert_eq!(
        Figures::parse("allocations"),
        Err("\"allocations\" is not a name and a number".to_owned())
    );
    assert_eq!(
        Figures::parse("allocations 1.5"),
        Err("\"allocations 1.5\" is not a name and a number".to_owned())
    );
}

#[test]
fn memory_is_held_exactly_and_the_rest_within_5_percent_either_way() {
    let recorded = figures(&[
        ("allocations", 2),
        ("peak-heap-bytes", 64),
        ("release instructions", 1000),
        ("release size", 2000),
    ]);
    let near = figures(&[
        ("allocations", 2),
        ("peak-heap-bytes", 64),
        ("release instructions", 950),
        ("release size", 2100),
    ]);
    assert_eq!(near.compare(&recorded), Vec::<String>::new());
    let far = figures(&[
        ("allocations", 3),
        ("peak-heap-bytes", 64),
        ("release instructions", 949),
        ("release size", 2101),
    ]);
    assert_eq!(
        far.compare(&recorded),
        [
            "allocations is 3, and 2 is recorded",
            "release instructions is 949, and 1000 is recorded",
            "release size is 2101, and 2000 is recorded",
        ]
    );
}

#[test]
fn the_peak_resident_memory_may_move_two_pages_and_a_figure_never_recorded_is_reported() {
    let recorded = figures(&[("debug peak-rss-kib", 60)]);
    assert_eq!(
        figures(&[("debug peak-rss-kib", 68)]).compare(&recorded),
        Vec::<String>::new()
    );
    assert_eq!(
        figures(&[("debug peak-rss-kib", 69), ("debug size", 1)]).compare(&recorded),
        [
            "debug peak-rss-kib is 69, and 60 is recorded",
            "debug size is 1, and no figure is recorded",
        ]
    );
}

#[test]
fn the_memory_figures_are_split_from_the_machine_s() {
    let measured = figures(&[
        ("allocations", 1),
        ("peak-heap-bytes", 32),
        ("release instructions", 1000),
        ("debug size", 2000),
    ]);
    assert_eq!(
        measured.memory(),
        figures(&[("allocations", 1), ("peak-heap-bytes", 32)])
    );
    assert_eq!(
        measured.machine(),
        figures(&[("release instructions", 1000), ("debug size", 2000)])
    );
}
