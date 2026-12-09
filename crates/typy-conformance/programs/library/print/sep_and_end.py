# requirement: LIB-01
# expect: runs
def mark() -> str:
    return ' | a separator of more than fifteen bytes | '


print(1, 2, 3, sep=', ')
print(1, 2, sep=mark(), end='.\n')
print('no newline', end='')
print(' then one', end=None)
print(4, 5, sep=None)
print(sep='-', end='empty\n')
