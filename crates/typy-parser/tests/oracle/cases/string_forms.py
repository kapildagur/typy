"""The forms of string values: joining, literal text, format specs and debug fields."""

who, width, items = 'nobody', 10, {'x': 1}

# Adjacent literals of every mix join into one value; the first literal gives the kind.
joined = ['a' 'b', u'a' 'b', 'a' u'b', U'a' u'b', b'a' b'b', rb'\x' Rb'y', b'' b'',
          '' '', '' f'', f'' '', f'' f'', f'{who}' '', '' f'{who}' '', u'' f'{who}',
          u'a' 'b' f'{who}', 'a' u'b' f'{who}', f'{who}' u'a', f'{who}' u'a' 'b',
          f'a' u'b', 'a' f'{who}' 'b' f'{who}c' 'd', f'{{' f'}}', t'{who}' t'{who}',
          t'a' t'b', t'' t'']
spanning = ('first'
            "second"
            f'{who}')

# CPython's tokenizer gives literal text in pieces: one ends after the first brace of a
# `{{` or a `}}`, and one after a `\N{...}` escape. A last piece that a line continuation
# leaves empty is dropped, and the text ends where the piece before it does.
pieces = [f'a{{b}}c', f'{{{who}}}', f'{who}{{', f'\N{BULLET}a\N{BULLET}',
          f'\N{RIGHT CURLY BRACKET}}}', f'a{{\
', f'a}}\
', f'\N{BULLET}\
', f'{{\
\
', f'{who}a{{\
{who}', t'a{{\
', t'\N{BULLET}\
', 'z' f'{{\
', f'''{{
\
''', f'\\N{{x}}', rf'\N{{x}}\
']

# A format spec of text that CPython's tokenizer gives as one token is a JoinedStr; of
# text it gives as several, with no field between them, a Constant.
specs = [f'{who:}', f'{who:>10}', f'{who:{width}}', f'{who:{width}>{width}}', f'{who:a{width}b}',
         f'{who:{width}:}', f'{who:{width:}}', f'{who:\n}', f'{who:\x41}', rf'{who:\n}',
         f'{who:\N{BULLET}}', f'{who:a\N{BULLET}}', f'{who:\N{BULLET}a}',
         f'{who:\N{BULLET}\N{BULLET}}', f'{who:{width}\N{BULLET}a}', f'{who=:\N{BULLET}a}',
         f'{who!r:\N{BULLET}a}', t'{who:\N{BULLET}a}', f'{who:{width:\N{BULLET}a}}',
         f'{who:\N{BULLET}\
}', f'''{who:\N{BULLET}\
}''', f'{who:a\
}', f'{who:\
}', f'''{who:a
b}''']

# A debug field keeps the text of its expression as written, comments dropped; a
# t-string's interpolation keeps it without the `=`.
debug = [f'{who=}', f'{who = }', f'{who=!s}', f'{who=:>10}', f'{who = !r:>10}', f'{who=:}',
         f'''{who # a comment
=}''', f'''{who # a comment with a quote '
=}''', f'''{'#' + who # a comment
=}''', f'''{who
=}''', f'{who=\
}', f'{"a\\" + who=}', f'{items["x"]=}', f'{who=}{width=}', f'{width==1=}',
         t'{who=}', t'{who = }', t'{who = !r:>10}', t'{ who }', t'''{who = # a comment
}''', t'''{who =\
\
}''', t'{who:{width=}}']

# Conversions are read from the name after `!`, normalized as names are.
conversions = [f'{who!r}', f'{who!s}', f'{who!a}', f'{who!ｒ}', t'{who!ｓ}']

# A str holds lone surrogates, and joining keeps two of them two code points.
surrogates = ['\ud800', '\ud83d' '\ude00', f'\ud83d' '\ude00', f'\ud83d{{\ude00',
              t'\ud83d' t'\ude00', f'{who:\ud800}', u'\ud800' 'a']
