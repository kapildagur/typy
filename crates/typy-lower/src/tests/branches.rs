//! `if` statements: a branch to a block for each branch, and a join whose parameters
//! take the locals the branches leave different.

use super::lowered;

#[test]
fn an_if_branches_on_its_test_s_truth_and_joins_the_locals_that_differ() {
    let text = lowered(
        "def pick(n: int) -> int:\n    \
             if n:\n        \
                 x = 1\n    \
             else:\n        \
                 x = n + 1\n    \
             return x\n",
    );
    assert!(
        text.contains(
            "function @pick(%0: Int) -> Int {\n\
             b0:\n  \
             %1 = int.truth %0\n  \
             branch %1, b1(), b2()\n\
             b1:\n  \
             %2 = const.int 1\n  \
             retain %2\n  \
             jump b3(%2)\n\
             b2:\n  \
             %3 = const.int 1\n  \
             %4 = int.add %0, %3\n  \
             jump b3(%4)\n\
             b3(%5: Int):\n  \
             retain %5\n  \
             release %5\n  \
             return %5\n\
             }\n"
        ),
        "{text}"
    );
}

#[test]
fn a_branch_that_returns_joins_nothing_and_one_that_both_return_ends_the_function() {
    let text = lowered(
        "def sign(n: int) -> int:\n    \
             if n < 0:\n        \
                 return -1\n    \
             return 1\n",
    );
    assert!(
        text.contains(
            "b1:\n  %3 = const.int 1\n  %4 = int.neg %3\n  return %4\nb2:\n  jump b3()\nb3:\n"
        ),
        "{text}"
    );
    let text = lowered(
        "def sign(n: int) -> int:\n    \
             if n:\n        \
                 return 1\n    \
             else:\n        \
                 return 0\n",
    );
    assert!(
        text.contains("  %3 = const.int 0\n  retain %3\n  return %3\n}\n"),
        "{text}"
    );
    assert!(!text.contains("b3"), "{text}");
}

#[test]
fn a_local_one_branch_leaves_unassigned_takes_a_value_with_nothing_to_release() {
    let text = lowered(
        "def f(n: int, s: str) -> None:\n    \
             if n:\n        \
                 a = 1\n        \
                 b = n > 2\n        \
                 c = s\n    \
             print(n)\n",
    );
    for line in [
        "  %9 = const.int 0\n  %10 = const.bool False\n  %11 = const.str \"\"\n  \
         jump b3(%9, %10, %11)\n",
        "b3(%6: Int, %7: Bool, %8: Str):\n",
    ] {
        assert!(text.contains(line), "{line}{text}");
    }
}

#[test]
fn a_parameter_a_branch_keeps_is_retained_so_the_join_owns_it() {
    let text = lowered(
        "def keep(n: int, flag: bool) -> int:\n    \
             if flag:\n        \
                 n = n + 1\n    \
             return n\n",
    );
    assert!(text.contains("b2:\n  retain %0\n  jump b3(%0)\n"), "{text}");
}

#[test]
fn the_truth_of_none_is_false_and_a_bool_test_is_its_own() {
    let text = lowered("if None:\n    print(1)\nflag = True\nif flag:\n    print(2)\n");
    assert!(
        text.contains("  %0 = const.bool False\n  branch %0, b1(), b2()\n"),
        "{text}"
    );
    assert!(
        text.contains("  %5 = global.load @flag\n  branch %5, b4(), b5()\n"),
        "{text}"
    );
}

#[test]
fn not_turns_its_operand_s_truth() {
    let text = lowered("print(not 7, not None, not (1 < 2))\n");
    for part in [
        "  %0 = const.int 7\n  %1 = int.truth %0\n  %2 = bool.not %1\n",
        "  %3 = const.bool False\n  %4 = bool.not %3\n",
        "  %7 = int.lt %5, %6\n  %8 = bool.not %7\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_conditional_expression_joins_its_values_in_a_parameter_it_owns() {
    let text = lowered(
        "def pick(n: int) -> int:\n    \
             return n if n else 7\n\
         print(None if 1 else None)\n",
    );
    for part in [
        "  %1 = int.truth %0\n  branch %1, b1(), b2()\nb1:\n  retain %0\n  jump b3(%0)\n",
        "b2:\n  %3 = const.int 7\n  retain %3\n  jump b3(%3)\nb3(%2: Int):\n  return %2\n",
        "b1:\n  jump b3()\nb2:\n  jump b3()\nb3:\n  %2 = const.str \"None\"\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn and_and_or_join_the_value_whose_truth_decides_and_release_the_others() {
    let text = lowered("def both(a: int, b: int) -> int:\n    return a and b + 1\n");
    for part in [
        "  %3 = int.truth %0\n  branch %3, b3(), b2()\n",
        "b1(%2: Int):\n  return %2\nb2:\n  retain %0\n  jump b1(%0)\n",
        "b3:\n  %4 = const.int 1\n  %5 = int.add %1, %4\n  jump b1(%5)\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
    let text = lowered("print((1 + 2) or 3, True or False, None and None)\n");
    for part in [
        "b2:\n  jump b1(%3)\nb3:\n  release %3\n  %5 = const.int 3\n",
        "b4(%6: Bool):\n",
        "b8:\n  jump b7()\nb9:\n  jump b7()\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_chain_compares_each_pair_releasing_each_operand_once_it_is_done() {
    let text = lowered("print(1 < 2 + 3 < 9)\n");
    for part in [
        "  %1 = const.int 1\n  %2 = const.int 2\n  %3 = const.int 3\n  %4 = int.add %2, %3\n  \
         %5 = int.lt %1, %4\n  branch %5, b2(), b3()\n",
        "b2:\n  %6 = const.int 9\n  %7 = int.lt %4, %6\n  release %4\n  jump b1(%7)\n",
        "b3:\n  release %4\n  jump b1(%5)\n",
        "b1(%0: Bool):\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}
