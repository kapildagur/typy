# requirement: LIB-01, DAT-05
# expect: runs
def code(text: str) -> int:
    return ord(text)


print(ord('a'), code('\xe9'), ord('\u20ac'), ord('\U0001f600'), ord('\ud800'))
word = 'caf\xe9'
total = 0
for i in range(len(word)):
    total = total + ord(word[i])
print(total)
