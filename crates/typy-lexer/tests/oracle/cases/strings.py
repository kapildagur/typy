"""String and bytes literals (LR 2.4.1)."""

plain = ['spam', "eggs", '', "", 'say "hello"', "don't"]
triple = ['''one
two''', """three "quoted" four""", '''''', """ending quote\""""]
prefixes = [r'\d', R"\d", u'u', U"U", b'b', B"B", br'\x', Br"\x", bR'\x', BR"\x",
            rb'\x', rB"\x", Rb'\x', RB"\x"]
escapes = ['\n\t\\\'\"', "\x41\101\u0041\U00000041\N{LATIN CAPITAL LETTER A}", b"\x00\xff"]
raw_quotes = [r"\"", r'\'', r"\\", r'a\
b']
joined = 'first' "second" '''third'''
continued = 'a string \
continued on the next line'
