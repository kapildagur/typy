# requirement: LIB-01, DAT-05
# expect: runs
def lowest(first: str, second: str) -> str:
    return min(first, second)


word = 'b' * 20
print(min('b', 'a'), max('b', 'a'), min('a', 'a'), max('ab', 'abc', 'b'))
print(min(word, 'c', word + 'a'), max(word, word), lowest('caf\xe9', 'cafe'))
print(max('\ud800', '\uffff'), max('x', 'y', key=None), lowest(word, word + word))
