# requirement: EXP-09, EXP-06, EXP-11, EXP-01
# expect: runs
def seen(name: str, value: int) -> int:
    print('evaluated', name)
    return value


def fails() -> int:
    return 1 // 0


def fails_text() -> str:
    return chr(-1)


print('and stops at the first false:', seen('a', 0) and seen('b', 1))
print('or stops at the first true:', seen('c', 2) or seen('d', 3))
print('and runs on when true:', seen('e', 4) and seen('f', 5))
print('or runs on when false:', seen('g', 0) or seen('h', 6))
print(0 and fails(), 7 or fails(), '' and fails_text(), 'x' or fails_text())
print(seen('i', 0) and seen('j', 1) or seen('k', 8))
print('chain stops at the first false:', seen('l', 3) < seen('m', 1) < seen('n', 2))
print('chain runs on:', seen('o', 1) < seen('p', 2) < seen('q', 3))
print('the chosen branch alone:', seen('r', 1) if seen('s', 0) else seen('t', 2))
if seen('u', 0) and fails():
    print('never')
while seen('v', 1) or fails():
    print('the loop test stops at its first true operand')
    break
print(not (seen('w', 0) and fails()))
print(('ab' * 10) and ('cd' * 10), ('' * 3) or ('g' * 20), ('h' * 20) or fails_text())
