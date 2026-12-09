# requirement: DAT-05, STD-07, EXC-24
# expect: runs
def at(text: str, index: int) -> str:
    return text[index]


print(at('abc', 2), at('abc', -3))
print(at('abc', 3))
