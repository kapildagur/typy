# requirement: EXP-02, STD-07, EXC-24
# expect: runs
def repeated(text: str, count: int) -> str:
    return text * count


print(repeated('ab', 2))
print(repeated('ab', 4611686018427387904))
