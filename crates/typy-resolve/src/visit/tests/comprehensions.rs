//! The first pass of list, set and dict comprehensions. CPython's dump shows them inlined
//! by its second pass, so each is compared with the generator expression of the same
//! parts, whose first pass the walk cases compare with CPython's: the two differ only in
//! the name of their block.

use super::first_pass;

/// Returns the first pass of `source`, its comprehension block renamed `<genexpr>`.
fn as_generator(source: &str, name: &str) -> String {
    first_pass(source)
        .expect("a valid comprehension")
        .replace(name, "<genexpr>")
}

#[test]
fn a_list_or_set_comprehension_records_what_its_generator_expression_records() {
    for (source, name) in [
        (
            "def f(xs, k):\n    return [x * k for x in xs if x for y in x]\n",
            "<listcomp>",
        ),
        (
            "def f(xs, k):\n    return {x * k for x in xs if x for y in x}\n",
            "<setcomp>",
        ),
        ("r = [lambda: a for a in b if (c := a)]\n", "<listcomp>"),
        (
            "async def f(y):\n    return [x async for x in y]\n",
            "<listcomp>",
        ),
    ] {
        let generator = source.replace(['[', '{'], "(").replace([']', '}'], ")");
        assert_eq!(
            as_generator(source, name),
            first_pass(&generator).expect("a valid generator expression"),
            "{source:?}"
        );
    }
}

#[test]
fn a_dict_comprehension_walks_its_value_before_its_key() {
    let comprehension = "r = {(lambda: a)(): (lambda: b)() for a, b in xs}\n";
    let generator = "r = (((lambda: b)(), (lambda: a)()) for a, b in xs)\n";
    assert_eq!(
        as_generator(comprehension, "<dictcomp>"),
        first_pass(generator).expect("a valid generator expression")
    );
}
