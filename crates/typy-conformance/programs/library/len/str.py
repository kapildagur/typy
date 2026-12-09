# requirement: LIB-01, DAT-05
# expect: runs
def count(text: str) -> int:
    return len(text)


print(len(''), len('ab'), count('caf\xe9'), count('\U0001f600x'))
print(len('a text of more than fifteen bytes'), len('ab' * 1000))
