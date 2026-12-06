# requirement: EXP-02, FUN-01
# expect: runs
def negated(value: int) -> int:
    return -value


total = 18446744073709551616
print(negated(total))
print(negated(negated(total)))
print(-total + total)
print(2 - -3)
