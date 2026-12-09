# requirement: EXP-10, DAT-05
# expect: runs
def empty(text: str) -> int:
    if text:
        return 0
    return 1


word = ''
print(empty(''), empty('a'), empty('caf\xe9'), 'yes' if word else 'no')
while word != 'xxx':
    word = word + 'x'
print(word or 'none', '' or 'fallback', 'first' and 'second', not word)
