# requirement: EXP-02, FUN-01
# expect: runs
def difference(minuend: int, subtrahend: int) -> int:
    return minuend - subtrahend


total = 100
total = total - 30
total -= 18446744073709551616
print(total)
print(difference(total, total))
print(difference(0, total))
