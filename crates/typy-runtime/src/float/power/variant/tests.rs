use super::{Features, features, fused};

/// The registers of `cpuid` of a CPU with every feature the choice reads, and the
/// highest leaves `highest` and `extended`.
fn registers(highest: u32, extended: u32) -> impl Fn(u32, u32) -> [u32; 4] + Copy {
    move |leaf, _| match leaf {
        0 => [highest, 0, 0, 0],
        1 => [0, 0, 1 << 12 | 1 << 27 | 1 << 28, 0],
        7 => [0, 1 << 5, 0, 0],
        0x8000_0000 => [extended, 0, 0, 0],
        0x8000_0001 => [0, 0, 1 << 16, 0],
        other => panic!("leaf {other:#x} is past the highest"),
    }
}

#[test]
fn features_are_read_only_from_the_leaves_a_cpu_has() {
    let all = Features {
        fma: true,
        avx: true,
        osxsave: true,
        avx_state: true,
        avx2: true,
        fma4: true,
    };
    assert_eq!(features(&registers(7, 0x8000_0001), &|| 0b111), all);
    assert_eq!(
        features(&registers(6, 0x8000_0000), &|| 0b111),
        Features {
            avx2: false,
            fma4: false,
            ..all
        }
    );
    assert_eq!(
        features(&registers(7, 0x8000_0001), &|| 0b011),
        Features {
            avx_state: false,
            ..all
        }
    );
    let without_xsave = |leaf, subleaf| match leaf {
        1 => [0, 0, 1 << 12 | 1 << 28, 0],
        _ => registers(7, 0x8000_0001)(leaf, subleaf),
    };
    let found = features(&without_xsave, &|| panic!("xgetbv without xsave"));
    assert!(!found.osxsave && !found.avx_state);
}

#[test]
fn the_fused_variant_is_taken_as_glibc_takes_its_fma_and_fma4_builds() {
    let all = Features {
        fma: true,
        avx: true,
        osxsave: true,
        avx_state: true,
        avx2: true,
        fma4: false,
    };
    assert!(all.fuse());
    assert!(
        Features {
            avx2: false,
            fma4: true,
            ..all
        }
        .fuse()
    );
    for without in [
        Features {
            fma: false,
            fma4: true,
            ..all
        },
        Features { avx2: false, ..all },
        Features { avx: false, ..all },
        Features {
            osxsave: false,
            ..all
        },
        Features {
            avx_state: false,
            ..all
        },
    ] {
        assert!(!without.fuse(), "{without:?}");
    }
}

#[test]
fn the_choice_is_made_once_and_kept() {
    let first = fused().is_some();
    assert_eq!(fused().is_some(), first);
}
