//! `for` over `range`: the range's arguments held in slots of the loop's own, a counter
//! that goes through the header with the locals the body assigns and grows by the step
//! before each jump back, and the slots released on each path that leaves the loop.

use super::lowered;

#[test]
fn a_for_carries_its_counter_with_the_locals_and_binds_its_target_to_it() {
    let text = lowered(
        "def total(n: int) -> int:\n    \
             sum = 0\n    \
             for i in range(n):\n        \
                 sum = sum + i\n    \
             return sum\n",
    );
    for part in [
        "  %2 = const.int 0\n  %3 = const.int 1\n  retain %2\n  retain %0\n  retain %3\n  \
         %7 = const.int 0\n  jump b1(%1, %7, %2)\n",
        "b1(%4: Int, %5: Int, %6: Int):\n  %8 = int.lt %6, %0\n  branch %8, b2(), b3()\n",
        "b2:\n  retain %6\n  release %5\n  %9 = int.add %4, %6\n  release %4\n  \
         %10 = int.add %6, %3\n  release %6\n  jump b1(%9, %6, %10)\n",
        "b3:\n  release %6\n  release %0\n  release %3\n  jump b4()\n",
        "b4:\n  retain %4\n  release %4\n  release %5\n  return %4\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_step_is_checked_once_then_its_sign_chooses_the_test_and_each_way_out_releases_the_range() {
    let text = lowered(
        "def f(n: int) -> int:\n    \
             for i in range(n, 0, -2):\n        \
                 if i == 4:\n            \
                     continue\n        \
                 if i == 1:\n            \
                     break\n        \
                 if i == 7:\n            \
                     return i\n    \
             else:\n        \
                 print(n)\n    \
             return 0\n",
    );
    for part in [
        "  %3 = int.neg %2\n  %4 = const.int 0\n  %5 = int.eq %3, %4\n  branch %5, b1(), b2()\n\
         b1:\n  raise ValueError \"range() arg 3 must not be zero\" line 2, error b3()\n\
         b2:\n  %6 = int.gt %3, %4\n  retain %0\n  retain %1\n  %9 = const.int 0\n  \
         jump b4(%9, %0)\n\
         b3:\n  release %3\n  propagate\n\
         b4(%7: Int, %8: Int):\n  branch %6, b5(), b6()\n\
         b5:\n  %11 = int.lt %8, %1\n  jump b7(%11)\n\
         b6:\n  %12 = int.gt %8, %1\n  jump b7(%12)\n\
         b7(%10: Bool):\n  branch %10, b8(), b9()\n",
        "b9:\n  release %8\n  release %1\n  release %3\n  \
         str.from_int %0 line 10, ok b20(), error b21()\n",
        "b21:\n  release %7\n  propagate\n",
        "b10:\n  %15 = int.add %8, %3\n  release %8\n  jump b4(%8, %15)\n",
        "b13:\n  release %8\n  release %1\n  release %3\n  jump b15()\n",
        "b15:\n  jump b22(%8)\n",
        "b17:\n  retain %8\n  release %8\n  release %8\n  release %1\n  release %3\n  \
         return %8\n",
        "b19:\n  %20 = int.add %8, %3\n  release %8\n  jump b4(%8, %20)\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn an_inner_loop_releases_its_own_range_before_its_else_leaves_the_outer_one() {
    let text = lowered(
        "def f(n: int) -> int:\n    \
             total = 0\n    \
             for i in range(n):\n        \
                 for j in range(i):\n            \
                     if j == 2:\n                \
                         break\n            \
                     total = total + j\n        \
                 else:\n            \
                     continue\n        \
                 break\n    \
             return total\n",
    );
    for part in [
        "b2:\n  retain %7\n  release %5\n  %11 = const.int 0\n  %12 = const.int 1\n  \
         retain %11\n  retain %7\n  retain %12\n  jump b4(%4, %6, %11)\n",
        "b6:\n  release %15\n  release %7\n  release %12\n  %21 = int.add %7, %3\n  \
         release %7\n  jump b1(%13, %7, %14, %21)\n",
        "b7:\n  release %15\n  release %7\n  release %12\n  jump b9()\n",
        "b11:\n  release %7\n  release %0\n  release %3\n  jump b12()\n",
        "b12:\n  jump b13(%13, %7, %15)\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_module_for_stores_its_target_in_its_global() {
    let text = lowered("for i in range(1, 3):\n    print(i)\n");
    for part in [
        "  retain %0\n  retain %1\n  retain %2\n  jump b1(%0)\n",
        "b2:\n  retain %3\n  global.store @i, %3\n  %5 = global.load @i\n",
        "  %8 = int.add %3, %2\n  release %3\n  jump b1(%8)\n",
        "b3:\n  release %3\n  release %1\n  release %2\n  jump b6()\n",
        "b5:\n  release %3\n  release %1\n  release %2\n  global.clear @i\n  propagate\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}
