# requirement: DAT-05
# expect: runs
def last(text: str) -> str:
    return text[len(text) - 1]


word = 'caf\xe9 \U0001f600!'
print(word[0], word[3], word[5], word[-1], word[-7], last(word))
longer = 'a text of more than fifteen bytes'
total = ''
for i in range(0, len(longer), 3):
    total = total + longer[i]
print(total, longer[-1] + longer[0])
