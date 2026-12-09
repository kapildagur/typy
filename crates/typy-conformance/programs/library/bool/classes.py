# requirement: LIB-01, EXP-10
# expect: runs
word = 'x' * 20
print(bool(), bool(0), bool(7), bool(-18446744073709551616), bool(True), bool(False))
print(bool(''), bool('a'), bool(word), bool(None), bool(1 < 2), bool(print()))
print(bool(word) and bool(word + 'y'), not bool(0), bool(bool(3)))
