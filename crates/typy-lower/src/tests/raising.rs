//! Calls that raise: the path of a call that raised releases what the frame holds, each
//! local, and in the module's code each global, then propagates the exception; each call
//! names the line of the source it is written on.

use super::{lowered, lowered_from};

#[test]
fn a_call_that_raised_releases_the_values_held_and_the_locals_then_propagates() {
    let text = lowered_from(
        "/home/ada/sum.py",
        "def f(n: int) -> int:\n    return n\n\n\n\
         def g(n: int) -> int:\n    total = n * 2\n    return (n + 1) + f(total)\n\n\n\
         result = g(3)\nprint(result * 2, g(\n    4))\n",
    );
    for part in [
        "source \"/home/ada/sum.py\"\n\nglobal @result: Int\n",
        "  %4 = int.add %0, %3\n  call @f(%2) line 7, ok b1(), error b2()\n",
        "b2:\n  release %4\n  release %2\n  propagate\n}\n",
        "  call @g(%0) line 10, ok b1(), error b2()\n",
        "b2:\n  global.clear @result\n  propagate\n",
        "  call @g(%5) line 11, ok b3(), error b4()\n",
        "b4:\n  release %4\n  global.clear @result\n  propagate\n",
        "  str.from_int %4 line 11, ok b5(), error b6()\n",
        "b6:\n  release %6\n  release %4\n  global.clear @result\n  propagate\n",
        "b8:\n  release %6\n  global.clear @result\n  propagate\n}\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_call_in_a_loop_releases_the_range_and_the_values_its_expression_holds() {
    let text = lowered(
        "def f(n: int) -> int:\n    return n\n\
         for i in range(f(2) + 1, f(5)):\n    print(1 < f(i) < 3, min(i + 1, f(i)))\n",
    );
    for part in [
        "b4:\n  release %3\n  global.clear @i\n  propagate\n",
        "b10:\n  release %7\n  release %5\n  release %6\n  global.clear @i\n  propagate\n",
        "b14:\n  release %18\n  release %7\n  release %5\n  release %6\n  global.clear @i\n  \
         propagate\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_shift_may_raise_and_its_path_that_raises_releases_both_operands() {
    let text = lowered(
        "def f(n: int, k: int) -> int:\n    return (n + 1) << (k * 2)\n\
         print(f(1, 2) >> 1)\n",
    );
    for part in [
        "  int.lshift %3, %5 line 2, ok b1(), error b2()\n\
         b1(%6: Int):\n  release %3\n  release %5\n  return %6\n\
         b2:\n  release %5\n  release %3\n  propagate\n",
        "  int.rshift %2, %3 line 3, ok b3(), error b4()\n",
        "b3(%4: Int):\n  release %2\n",
        "b4:\n  release %2\n  propagate\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_repetition_takes_the_str_first_whichever_side_it_is_written_on() {
    let text = lowered("word = 'ab'\nprint(word * 3, 2 * word)\n");
    for part in [
        "  %2 = const.int 3\n  str.repeat %1, %2 line 2, ok b1(), error b2()\nb1(%3: Str):\n",
        "  %4 = const.int 2\n  %5 = global.load @word\n  \
         str.repeat %5, %4 line 2, ok b3(), error b4()\n",
        "b4:\n  release %3\n  global.clear @word\n  propagate\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn an_index_of_a_str_may_raise_and_its_path_that_raises_releases_both_operands() {
    let text = lowered("def name() -> str:\n    return 'ab'\nprint(name()[len(name()) - 1])\n");
    assert!(text.contains("str.getitem %"), "{text}");
    let raised = text
        .split("str.getitem ")
        .nth(1)
        .and_then(|rest| rest.split("error ").nth(1))
        .and_then(|rest| rest.split('(').next())
        .expect("the error block of the index");
    let block = format!("\n{raised}:\n  release %");
    assert!(text.contains(&block), "{block}{text}");
}

#[test]
fn ord_and_chr_may_raise_and_hold_their_argument_until_they_give_a_value() {
    let text = lowered("def name() -> str:\n    return 'a'\nprint(chr(ord(name()) + 1))\n");
    for part in [
        "b1(%0: Str):\n  str.ord %0 line 3, ok b3(), error b4()\n",
        "b4:\n  release %0\n  propagate\n",
        "b3(%1: Int):\n  release %0\n",
        "  str.chr %3 line 3, ok b5(), error b6()\n",
        "b6:\n  release %3\n  propagate\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}
