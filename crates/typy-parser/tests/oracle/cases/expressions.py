# Every kind of expression.
a = b if c else d
a = lambda: 0
a = lambda x, /, y=1, *args, z, w=2, **kwargs: x
a = lambda *, key: key
a = lambda x, y=1, /: x
a = not a and b or c and not d
a = 1 < b <= c == d != e > f >= g is h is not i in j not in k
a = b | c ^ d & e << f >> g + h - i * j / k // l % m @ n ** -o ** +p
a = ~b
a = await_value
a = (yield)
a = [1, 2, *rest]
a = (1,)
a = ()
a = (1, 2, *rest)
a = {1, 2, *rest}
a = {"key": 1, **rest, other: 2}
a = {}
a = [x for x in range(10) if x if x > 2 for y in x]
a = {x for x in y}
a = {x: y for x, y in z}
a = {**x for x in y}
a = (x for x in y)
a = [*x for x in y]
a = f(x for x in y)
a = f(a, *args, key=value, **kwargs)
a = f(*args, a, **kwargs, key=value)
a = f(a)(b)[c].d
a = b[1:2, ::3, 4:, :5, ...]
a = b[c:d:e]
a = b[*c]
a = b[c, *d]
a = (b := 10)
a = [b := 1, c := 2]
a = f(b := 1)
a = b[c := 1]
a = ...
a = None, True, False
a = 1_000, 0x_ff, 0o17, 0b101, 1.5e-3, 2j, .5, 5.
a = "string" 'more' """triple""" '''single'''
a = u"unicode" "plain"
a = "plain" u"unicode"
a = b"bytes" rb"raw" Rb"raw"
a = r"raw\n" R"Raw"
a = f"{x}" "plain" f"{y!r:>{width}}"
a = f"{x=}" f"{x = }" f"{x=!s}" f"{x=:>10}" f"{x!a}"
a = f"{'nested' + f'{inner}'}" f"{x:{y}.{z}}"
a = f"""{
    x  # a comment
    +
    y
=}"""
a = f"{{literal}} {x}"
a = f"" f"{x}" ""
a = t"{x}" t"literal {y!r:>{width}}"
a = t"{x=}" t"{x = :>5}"
a = rf"\d{x}" fr"{x}\d"
a = Rt"{x}" tr"{y}"
a = "implicit" \
    "continuation"
a = (
    "parenthesized"
    "concatenation"
)
a = x.y.z
a = x if y else z if w else v
a = -1
a = --1
a = not not x
a = lambda: (yield)
a = [i for i in range(3)][0]
a = b"\x00\xff" b"\n"
a = "\N{LATIN SMALL LETTER A}é\U0001F600\x41\101"
