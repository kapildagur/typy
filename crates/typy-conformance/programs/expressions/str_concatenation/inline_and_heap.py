# requirement: EXP-02, DAT-05
# expect: runs
def joined(left: str, right: str) -> str:
    return left + right


word = 'ab' + 'cd'
print(word, joined(word, ''), joined('', word))
longer = joined('fifteen bytes!!', '+') + ' and more'
print(longer, joined('caf', '\xe9') + '\U0001f600')
total = ''
for i in range(5):
    total = total + 'x' + total
print(total)
