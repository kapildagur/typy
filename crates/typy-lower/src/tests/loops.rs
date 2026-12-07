//! `while` loops: a header whose parameters take the locals the body assigns, a back
//! edge from the body and each `continue`, and a join after the loop of the paths at
//! its `break` statements and through its `else`.

use super::lowered;

#[test]
fn a_loop_carries_the_locals_its_body_assigns_through_its_header() {
    let text = lowered(
        "def total(n: int) -> int:\n    \
             sum = 0\n    \
             while n:\n        \
                 sum = sum + n\n        \
                 n = n - 1\n    \
             return sum\n",
    );
    for part in [
        "  %1 = const.int 0\n  retain %1\n  retain %0\n  jump b1(%0, %1)\n",
        "b1(%2: Int, %3: Int):\n  %4 = int.truth %2\n  branch %4, b2(), b3()\n",
        "  %5 = int.add %3, %2\n  release %3\n  %6 = const.int 1\n  %7 = int.sub %2, %6\n  \
         release %2\n  jump b1(%7, %5)\n",
        "b3:\n  jump b4()\nb4:\n  retain %3\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn break_leaves_through_a_block_of_its_own_and_continue_goes_back_to_the_test() {
    let text = lowered(
        "def find(n: int) -> int:\n    \
             while True:\n        \
                 n = n + 1\n        \
                 if n == 3:\n            \
                     continue\n        \
                 if n > 5:\n            \
                     break\n    \
             return n\n",
    );
    for part in [
        "b1(%1: Int):\n  %2 = const.bool True\n  branch %2, b2(), b3()\n",
        "b3:\n  jump b11(%1)\nb4:\n  jump b1(%4)\n",
        "b7:\n  jump b9()\n",
        "b9:\n  jump b11(%4)\nb10:\n  jump b1(%4)\nb11(%9: Int):\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_loop_s_else_runs_as_its_test_turns_false_and_joins_its_breaks() {
    let text = lowered(
        "def search(n: int) -> int:\n    \
             while n:\n        \
                 if n == 2:\n            \
                     found = n\n            \
                     break\n        \
                 n = n - 1\n    \
             else:\n        \
                 found = 0\n    \
             return found\n",
    );
    for part in [
        "  retain %0\n  %3 = const.int 0\n  jump b1(%0, %3)\n",
        "b3:\n  %9 = const.int 0\n  retain %9\n  release %2\n  jump b8(%9)\n",
        "b4:\n  retain %1\n  release %2\n  jump b6()\n",
        "b6:\n  jump b8(%1)\n",
        "b8(%10: Int):\n  retain %10\n  release %1\n  release %10\n  return %10\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_module_loop_stores_its_variables_in_their_globals() {
    let text = lowered("n = 3\nwhile n:\n    n = n - 1\nprint(n)\n");
    for part in [
        "b1:\n  %1 = global.load @n\n  %2 = int.truth %1\n  branch %2, b2(), b3()\n",
        "  global.store @n, %5\n  jump b1()\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_body_that_always_leaves_and_an_else_that_returns_go_back_to_no_test() {
    let text = lowered(
        "def once(n: int) -> int:\n    \
             while n:\n        \
                 n = n - 1\n        \
                 break\n    \
             else:\n        \
                 return 0\n    \
             return n\n",
    );
    for part in [
        "b2:\n  %3 = const.int 1\n  %4 = int.sub %1, %3\n  release %1\n  jump b4()\n",
        "b3:\n  %5 = const.int 0\n  retain %5\n  release %1\n  return %5\n",
        "b4:\n  jump b5()\nb5:\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
    assert!(!text.contains("jump b1(%4)"), "{text}");
}
