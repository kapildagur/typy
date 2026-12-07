# requirement: EXP-10, CST-01
# expect: runs
def truth(value: int) -> int:
    if value:
        return 1
    return 0


print(truth(0), truth(7), truth(-7), truth(18446744073709551616))
flag = 3 > 2
if flag:
    print(10)
if None:
    print(11)
else:
    print(12)
