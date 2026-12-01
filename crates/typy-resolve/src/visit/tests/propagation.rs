//! Errors that sit in one part of a construct, so the first pass must walk into that part
//! and stop there: a parameter `__debug__` of a lambda in each place an expression goes,
//! a capture of `__debug__` in each kind of pattern, and walrus targets that an iteration
//! target rebinds, each checked against CPython 3.15's first pass.

use super::first_pass_error;

/// Each source with the error CPython's first pass raises for it: its message, and its
/// place as CPython gives it, line, offset, end line and end offset, offsets in bytes.
const CASES: [(&str, &str, &str, [i64; 4]); 63] = [
    (
        "error-in-or-operand",
        "a or (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 14, 1, 23],
    ),
    (
        "error-in-right-operand",
        "a + (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 13, 1, 22],
    ),
    (
        "error-in-unary-operand",
        "-(lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 10, 1, 19],
    ),
    (
        "error-in-lambda-default",
        "lambda a=(lambda __debug__: 0): 0\n",
        "cannot assign to __debug__",
        [1, 18, 1, 27],
    ),
    (
        "error-in-lambda-keyword-default",
        "lambda *, a=(lambda __debug__: 0): 0\n",
        "cannot assign to __debug__",
        [1, 21, 1, 30],
    ),
    (
        "error-in-conditional-test",
        "a if (lambda __debug__: 0) else b\n",
        "cannot assign to __debug__",
        [1, 14, 1, 23],
    ),
    (
        "error-in-conditional-body",
        "(lambda __debug__: 0) if a else b\n",
        "cannot assign to __debug__",
        [1, 9, 1, 18],
    ),
    (
        "error-in-conditional-else",
        "a if b else (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 21, 1, 30],
    ),
    (
        "error-in-dict-key",
        "{(lambda __debug__: 0): 1}\n",
        "cannot assign to __debug__",
        [1, 10, 1, 19],
    ),
    (
        "error-in-dict-value",
        "{1: (lambda __debug__: 0)}\n",
        "cannot assign to __debug__",
        [1, 13, 1, 22],
    ),
    (
        "error-in-set-element",
        "{(lambda __debug__: 0)}\n",
        "cannot assign to __debug__",
        [1, 10, 1, 19],
    ),
    (
        "error-in-comparison-left",
        "(lambda __debug__: 0) < a\n",
        "cannot assign to __debug__",
        [1, 9, 1, 18],
    ),
    (
        "error-in-comparison-right",
        "a < (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 13, 1, 22],
    ),
    (
        "error-in-call-argument",
        "f((lambda __debug__: 0))\n",
        "cannot assign to __debug__",
        [1, 11, 1, 20],
    ),
    (
        "error-in-call-keyword",
        "f(k=(lambda __debug__: 0))\n",
        "cannot assign to __debug__",
        [1, 13, 1, 22],
    ),
    (
        "error-in-f-string-field",
        "f'{(lambda __debug__: 0)}'\n",
        "cannot assign to __debug__",
        [1, 12, 1, 21],
    ),
    (
        "error-in-f-string-spec",
        "f'{a:{(lambda __debug__: 0)}}'\n",
        "cannot assign to __debug__",
        [1, 15, 1, 24],
    ),
    (
        "error-in-t-string-field",
        "t'{(lambda __debug__: 0)}'\n",
        "cannot assign to __debug__",
        [1, 12, 1, 21],
    ),
    (
        "error-in-t-string-spec",
        "t'{a:{(lambda __debug__: 0)}}'\n",
        "cannot assign to __debug__",
        [1, 15, 1, 24],
    ),
    (
        "error-in-attribute-value",
        "(lambda __debug__: 0).a\n",
        "cannot assign to __debug__",
        [1, 9, 1, 18],
    ),
    (
        "error-in-subscript-value",
        "(lambda __debug__: 0)[a]\n",
        "cannot assign to __debug__",
        [1, 9, 1, 18],
    ),
    (
        "error-in-subscript-slice",
        "a[(lambda __debug__: 0)]\n",
        "cannot assign to __debug__",
        [1, 11, 1, 20],
    ),
    (
        "error-in-starred",
        "[*(lambda __debug__: 0)]\n",
        "cannot assign to __debug__",
        [1, 11, 1, 20],
    ),
    (
        "error-in-slice-lower",
        "a[(lambda __debug__: 0):]\n",
        "cannot assign to __debug__",
        [1, 11, 1, 20],
    ),
    (
        "error-in-slice-upper",
        "a[:(lambda __debug__: 0)]\n",
        "cannot assign to __debug__",
        [1, 12, 1, 21],
    ),
    (
        "error-in-slice-step",
        "a[::(lambda __debug__: 0)]\n",
        "cannot assign to __debug__",
        [1, 13, 1, 22],
    ),
    (
        "error-in-list-element",
        "[(lambda __debug__: 0)]\n",
        "cannot assign to __debug__",
        [1, 10, 1, 19],
    ),
    (
        "error-in-yield-value",
        "def f():\n    yield (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [2, 19, 2, 28],
    ),
    (
        "error-in-await-value",
        "async def f():\n    await (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [2, 19, 2, 28],
    ),
    (
        "error-in-walrus-value",
        "(a := (lambda __debug__: 0))\n",
        "cannot assign to __debug__",
        [1, 15, 1, 24],
    ),
    (
        "error-in-comprehension-condition",
        "[x for x in y if (lambda __debug__: 0)]\n",
        "cannot assign to __debug__",
        [1, 26, 1, 35],
    ),
    (
        "error-in-later-comprehension-condition",
        "[x for a in b for c in d if (lambda __debug__: 0)]\n",
        "cannot assign to __debug__",
        [1, 37, 1, 46],
    ),
    (
        "error-in-dict-comprehension-value",
        "{k: (lambda __debug__: 0) for k in y}\n",
        "cannot assign to __debug__",
        [1, 13, 1, 22],
    ),
    (
        "walrus-in-iteration-target-in-function",
        "def f():\n    [x for a[(b := 1)] in y]\n",
        "comprehension inner loop cannot rebind assignment expression target 'b'",
        [2, 15, 2, 16],
    ),
    (
        "walrus-in-iteration-target-in-module",
        "[x for a[(b := 1)] in y]\n",
        "comprehension inner loop cannot rebind assignment expression target 'b'",
        [1, 11, 1, 12],
    ),
    (
        "class-cell-in-iteration-target-rebinds-walrus-target",
        "def f():\n    [x for b in c if (__class__ := 1) for a[super()] in y]\n",
        "comprehension inner loop cannot rebind assignment expression target '__class__'",
        [2, 45, 2, 50],
    ),
    (
        "error-in-function-default",
        "def f(a=(lambda __debug__: 0)): pass\n",
        "cannot assign to __debug__",
        [1, 17, 1, 26],
    ),
    (
        "error-in-function-keyword-default",
        "def f(*, a=(lambda __debug__: 0)): pass\n",
        "cannot assign to __debug__",
        [1, 20, 1, 29],
    ),
    (
        "error-in-function-decorator",
        "@(lambda __debug__: 0)\ndef f(): pass\n",
        "cannot assign to __debug__",
        [1, 10, 1, 19],
    ),
    (
        "error-in-class-decorator",
        "@(lambda __debug__: 0)\nclass C: pass\n",
        "cannot assign to __debug__",
        [1, 10, 1, 19],
    ),
    (
        "error-in-class-keyword",
        "class C(k=(lambda __debug__: 0)): pass\n",
        "cannot assign to __debug__",
        [1, 19, 1, 28],
    ),
    (
        "debug-annotated-in-parentheses",
        "(__debug__): int = 3\n",
        "cannot assign to __debug__",
        [1, 2, 1, 11],
    ),
    (
        "error-in-annotated-target",
        "(lambda __debug__: 0).a: int\n",
        "cannot assign to __debug__",
        [1, 9, 1, 18],
    ),
    (
        "error-in-return-value",
        "def f():\n    return (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [2, 20, 2, 29],
    ),
    (
        "error-in-augmented-value",
        "a += (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 14, 1, 23],
    ),
    (
        "error-in-async-for-iterable",
        "async def f():\n    async for a in (lambda __debug__: 0): pass\n",
        "cannot assign to __debug__",
        [2, 28, 2, 37],
    ),
    (
        "error-in-while-test",
        "while (lambda __debug__: 0): pass\n",
        "cannot assign to __debug__",
        [1, 15, 1, 24],
    ),
    (
        "error-in-match-subject",
        "match (lambda __debug__: 0):\n    case _: pass\n",
        "cannot assign to __debug__",
        [1, 15, 1, 24],
    ),
    (
        "error-in-raise-exception",
        "raise (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 15, 1, 24],
    ),
    (
        "error-in-raise-cause",
        "raise a from (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 22, 1, 31],
    ),
    (
        "error-in-assert-test",
        "assert (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 16, 1, 25],
    ),
    (
        "error-in-assert-message",
        "assert a, (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [1, 19, 1, 28],
    ),
    (
        "error-in-async-with-context",
        "async def f():\n    async with (lambda __debug__: 0): pass\n",
        "cannot assign to __debug__",
        [2, 24, 2, 33],
    ),
    (
        "error-in-for-iterable",
        "for a in (lambda __debug__: 0): pass\n",
        "cannot assign to __debug__",
        [1, 18, 1, 27],
    ),
    (
        "error-in-for-body",
        "for a in b:\n    (lambda __debug__: 0)\n",
        "cannot assign to __debug__",
        [2, 13, 2, 22],
    ),
    (
        "error-in-with-context",
        "with (lambda __debug__: 0): pass\n",
        "cannot assign to __debug__",
        [1, 14, 1, 23],
    ),
    (
        "error-in-handler-type",
        "try:\n    pass\nexcept (lambda __debug__: 0):\n    pass\n",
        "cannot assign to __debug__",
        [3, 16, 3, 25],
    ),
    (
        "error-in-match-guard",
        "match a:\n    case b if (lambda __debug__: 0): pass\n",
        "cannot assign to __debug__",
        [2, 23, 2, 32],
    ),
    (
        "debug-in-mapping-pattern",
        "match a:\n    case {1: __debug__}: pass\n",
        "cannot assign to __debug__",
        [2, 14, 2, 23],
    ),
    (
        "debug-in-class-pattern",
        "match a:\n    case C(__debug__): pass\n",
        "cannot assign to __debug__",
        [2, 12, 2, 21],
    ),
    (
        "debug-in-class-keyword-pattern",
        "match a:\n    case C(k=__debug__): pass\n",
        "cannot assign to __debug__",
        [2, 14, 2, 23],
    ),
    (
        "debug-in-as-pattern",
        "match a:\n    case [__debug__] as b: pass\n",
        "cannot assign to __debug__",
        [2, 11, 2, 20],
    ),
    (
        "debug-in-or-pattern",
        "match a:\n    case 1 | [__debug__]: pass\n",
        "cannot assign to __debug__",
        [2, 15, 2, 24],
    ),
];

#[test]
fn an_error_in_any_part_of_a_construct_stops_the_walk_where_cpython_s_stops() {
    let mut differences = Vec::new();
    for (name, source, message, place) in CASES {
        let actual = first_pass_error(source);
        if actual != (message.to_owned(), place) {
            differences.push(format!(
                "{name}: CPython {message:?} {place:?}, resolver {actual:?}"
            ));
        }
    }
    assert!(
        differences.is_empty(),
        "{} of {} differ:\n{}",
        differences.len(),
        CASES.len(),
        differences.join("\n")
    );
}
