use proptest::prelude::*;

use super::Flags;

/// Each flag with CPython's value, as `pycore_symtable.h` defines it.
const CPYTHON: [(Flags, u32); 11] = [
    (Flags::DEF_GLOBAL, 1),
    (Flags::DEF_LOCAL, 2),
    (Flags::DEF_PARAM, 4),
    (Flags::DEF_NONLOCAL, 8),
    (Flags::USE, 16),
    (Flags::DEF_FREE_CLASS, 64),
    (Flags::DEF_IMPORT, 128),
    (Flags::DEF_ANNOT, 256),
    (Flags::DEF_COMP_ITER, 512),
    (Flags::DEF_TYPE_PARAM, 1024),
    (Flags::DEF_COMP_CELL, 2048),
];

#[test]
fn each_flag_has_cpython_s_bit() {
    for (flag, bits) in CPYTHON {
        assert_eq!(flag.bits(), bits, "{flag}");
    }
}

#[test]
fn a_binding_is_a_local_a_parameter_or_an_import() {
    assert_eq!(
        Flags::DEF_BOUND,
        Flags::DEF_LOCAL | Flags::DEF_PARAM | Flags::DEF_IMPORT
    );
    assert_eq!(Flags::DEF_BOUND.bits(), 134);
}

#[test]
fn contains_asks_for_every_flag_and_intersects_for_any() {
    let flags = Flags::DEF_LOCAL | Flags::USE;
    assert!(flags.contains(Flags::DEF_LOCAL));
    assert!(flags.contains(Flags::DEF_LOCAL | Flags::USE));
    assert!(!flags.contains(Flags::DEF_LOCAL | Flags::DEF_PARAM));
    assert!(flags.contains(Flags::empty()));
    assert!(flags.intersects(Flags::DEF_BOUND));
    assert!(!Flags::USE.intersects(Flags::DEF_BOUND));
    assert!(!flags.intersects(Flags::empty()));
}

#[test]
fn no_flag_is_the_empty_set_and_the_default() {
    assert!(Flags::empty().is_empty());
    assert_eq!(Flags::default(), Flags::empty());
    assert!(!Flags::USE.is_empty());
    assert_eq!(Flags::empty().bits(), 0);
}

#[test]
fn flags_join_with_or_and_or_assign() {
    let mut flags = Flags::DEF_PARAM;
    flags |= Flags::USE;
    assert_eq!(flags, Flags::DEF_PARAM | Flags::USE);
    assert_eq!(flags.bits(), 20);
    assert_eq!(Flags::USE.union(Flags::DEF_PARAM), flags);
}

#[test]
fn flags_are_named_as_cpython_names_them_in_the_order_of_their_bits() {
    assert_eq!(
        (Flags::USE | Flags::DEF_LOCAL | Flags::DEF_COMP_ITER).to_string(),
        "DEF_LOCAL|USE|DEF_COMP_ITER"
    );
    assert_eq!(Flags::DEF_COMP_CELL.to_string(), "DEF_COMP_CELL");
    assert_eq!(Flags::empty().to_string(), "-");
    assert_eq!(
        format!("{:?}", Flags::DEF_PARAM | Flags::USE),
        "Flags(DEF_PARAM|USE)"
    );
    let every = CPYTHON
        .iter()
        .fold(Flags::empty(), |flags, &(flag, _)| flags | flag);
    let names: Vec<&str> = every.names().collect();
    assert_eq!(
        names,
        [
            "DEF_GLOBAL",
            "DEF_LOCAL",
            "DEF_PARAM",
            "DEF_NONLOCAL",
            "USE",
            "DEF_FREE_CLASS",
            "DEF_IMPORT",
            "DEF_ANNOT",
            "DEF_COMP_ITER",
            "DEF_TYPE_PARAM",
            "DEF_COMP_CELL"
        ]
    );
}

/// Flags made of any of CPython's eleven.
fn flags() -> impl Strategy<Value = Flags> {
    proptest::bits::u16::between(0, 11).prop_map(|chosen| {
        CPYTHON
            .iter()
            .enumerate()
            .filter(|&(index, _)| chosen & (1 << index) != 0)
            .fold(Flags::empty(), |flags, (_, &(flag, _))| flags | flag)
    })
}

proptest! {
    #[test]
    fn a_union_holds_both_and_its_bits_are_theirs(left in flags(), right in flags()) {
        let both = left | right;
        prop_assert!(both.contains(left) && both.contains(right));
        prop_assert_eq!(both.bits(), left.bits() | right.bits());
    }

    #[test]
    fn the_names_give_back_the_flags(chosen in flags()) {
        let named = chosen.names().fold(Flags::empty(), |flags, name| {
            let (flag, _) = CPYTHON
                .iter()
                .copied()
                .find(|&(flag, _)| flag.to_string() == name)
                .expect("a name of a flag");
            flags | flag
        });
        prop_assert_eq!(named, chosen);
    }
}
