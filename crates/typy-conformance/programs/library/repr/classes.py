# requirement: LIB-01, DAT-05
# expect: runs
def shown(text: str) -> str:
    return 'value: ' + repr(text)


word = 'it' * 10 + "'s"
print(repr(7), repr(-18446744073709551616), repr(True), repr(None), repr(''))
print(repr('abc'), repr("it's"), repr('say "hi"'), repr('it\'s "x"'), repr('a\\b'))
print(repr('\t\n\r\x00\x7f'), repr('caf\xe9'), repr('\xa0\u2028'), repr('\U0001f600'))
print(repr(word), len(repr(word)), repr(repr('a')), repr(str(5)) == "'5'")
print(shown(word), shown('x' * 30), shown(''))
