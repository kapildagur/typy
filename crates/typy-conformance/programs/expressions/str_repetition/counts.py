# requirement: EXP-02, DAT-05
# expect: runs
def repeated(text: str, count: int) -> str:
    return text * count


print(repeated('ab', 3), 2 * 'xy', repeated('ab', 0) + '|', repeated('ab', -5) + '|')
print(repeated('ab', 1), repeated('', 1 << 40) + '|', 'caf\xe9' * 3)
print(repeated('a longer text, ', 4))
print('-' * 40)
