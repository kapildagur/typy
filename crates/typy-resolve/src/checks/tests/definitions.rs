//! Errors of definitions, and the order the code generator finds them in: type
//! parameters without a default after one with a default, then the order of decorators,
//! defaults, type parameters, annotations, bodies, class bases and keywords, and the
//! annotations of a module or a class, deferred after its body.

use super::{Case, differences};

/// Each source with the error CPython's `compile()` raises for it.
const CASES: [Case; 32] = [
    (
        "non-default-type-param",
        "def f[T = int, U]():\n    pass\n",
        "SyntaxError",
        "non-default type parameter 'U' follows default type parameter",
        Some([1, 16, 1, 17]),
    ),
    (
        "non-default-type-param-tuple",
        "def f[T = int, *Ts]():\n    pass\n",
        "SyntaxError",
        "non-default type parameter 'Ts' follows default type parameter",
        Some([1, 16, 1, 19]),
    ),
    (
        "non-default-type-param-spec",
        "class C[T = int, **P]:\n    pass\n",
        "SyntaxError",
        "non-default type parameter 'P' follows default type parameter",
        Some([1, 18, 1, 21]),
    ),
    (
        "non-default-type-param-alias",
        "type A[T = int, U] = int\n",
        "SyntaxError",
        "non-default type parameter 'U' follows default type parameter",
        Some([1, 17, 1, 18]),
    ),
    (
        "class-body-before-keywords",
        "class C(k=1, k=2):\n    x = *a\n",
        "SyntaxError",
        "can't use starred expression here",
        Some([2, 9, 2, 11]),
    ),
    (
        "class-body-before-bases",
        "class C(g(j=1, j=2)):\n    x = *a\n",
        "SyntaxError",
        "can't use starred expression here",
        Some([2, 9, 2, 11]),
    ),
    (
        "class-decorator-before-body",
        "@f(k=1, k=2)\nclass C:\n    x = *a\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 9, 1, 12]),
    ),
    (
        "generic-class-bases-after-body",
        "class C[T](g(j=1, j=2)):\n    x = *a\n",
        "SyntaxError",
        "can't use starred expression here",
        Some([2, 9, 2, 11]),
    ),
    (
        "type-param-bound-before-order",
        "def f[T = int, U: f(k=1, k=2)](): pass\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 26, 1, 29]),
    ),
    (
        "type-param-default-error-first",
        "def f[T = f(k=1, k=2), U](): pass\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 18, 1, 21]),
    ),
    (
        "type-param-in-alias",
        "type A[T = int, *Ts] = int\n",
        "SyntaxError",
        "non-default type parameter 'Ts' follows default type parameter",
        Some([1, 17, 1, 20]),
    ),
    (
        "type-param-spec-in-class",
        "class C[T = int, **P]: pass\n",
        "SyntaxError",
        "non-default type parameter 'P' follows default type parameter",
        Some([1, 18, 1, 21]),
    ),
    (
        "decorator-before-default",
        "@f(k=1, k=2)\ndef f(a=g(j=1, j=2)): pass\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 9, 1, 12]),
    ),
    (
        "default-before-annotation",
        "def f(a: f(k=1, k=2) = g(j=1, j=2)): pass\n",
        "SyntaxError",
        "keyword argument repeated: j",
        Some([1, 31, 1, 34]),
    ),
    (
        "keyword-default-before-annotation",
        "def f(*, a: f(k=1, k=2) = g(j=1, j=2)): pass\n",
        "SyntaxError",
        "keyword argument repeated: j",
        Some([1, 34, 1, 37]),
    ),
    (
        "annotation-before-body",
        "def f(a: f(k=1, k=2)):\n    x = *a\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 17, 1, 20]),
    ),
    (
        "return-annotation-after-parameters",
        "def f(a: f(k=1, k=2)) -> g(j=1, j=2): pass\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 17, 1, 20]),
    ),
    (
        "vararg-annotation-before-keyword-only",
        "def f(*a: f(k=1, k=2), b: g(j=1, j=2)): pass\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 18, 1, 21]),
    ),
    (
        "starred-annotation-value",
        "def f(*a: *f(k=1, k=2)): pass\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 19, 1, 22]),
    ),
    (
        "lambda-default-before-body",
        "lambda a=f(k=1, k=2): g(j=1, j=2)\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 17, 1, 20]),
    ),
    (
        "type-alias-value",
        "type A = f(k=1, k=2)\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 17, 1, 20]),
    ),
    (
        "module-annotation-after-body",
        "x: f(k=1, k=2)\ny = *a\n",
        "SyntaxError",
        "can't use starred expression here",
        Some([2, 5, 2, 7]),
    ),
    (
        "class-annotation-after-body",
        "class C:\n    x: f(k=1, k=2)\n    y = *a\n",
        "SyntaxError",
        "can't use starred expression here",
        Some([3, 9, 3, 11]),
    ),
    (
        "annotated-attribute-target",
        "f(k=1, k=2).a: int\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 8, 1, 11]),
    ),
    (
        "annotated-subscript-target",
        "a[f(k=1, k=2)]: int\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 10, 1, 13]),
    ),
    (
        "annotated-subscript-slice",
        "a[1:f(k=1, k=2)]: int\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 12, 1, 15]),
    ),
    (
        "annotated-subscript-tuple-slice",
        "a[1, 2:f(k=1, k=2)]: int\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 15, 1, 18]),
    ),
    (
        "annotated-value-before-annotation",
        "x: g(j=1, j=2) = f(k=1, k=2)\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 25, 1, 28]),
    ),
    (
        "annotated-target-with-value",
        "f(k=1, k=2).a: int = 1\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 8, 1, 11]),
    ),
    (
        "annotated-subscript-value",
        "f(k=1, k=2)[0]: int\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 8, 1, 11]),
    ),
    (
        "annotated-subscript-lower",
        "a[f(k=1, k=2):]: int\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 10, 1, 13]),
    ),
    (
        "annotated-subscript-step",
        "a[::f(k=1, k=2)]: int\n",
        "SyntaxError",
        "keyword argument repeated: k",
        Some([1, 12, 1, 15]),
    ),
];

#[test]
fn each_source_is_refused_as_cpython_s_code_generator_refuses_it() {
    let found = differences(&CASES);
    assert!(
        found.is_empty(),
        "{} of {} differ:\n{}",
        found.len(),
        CASES.len(),
        found.join("\n")
    );
}
