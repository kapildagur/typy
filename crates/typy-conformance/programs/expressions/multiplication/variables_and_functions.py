# requirement: EXP-02, FUN-01
# expect: runs
def square(value: int) -> int:
    return value * value


total = 3
total *= 1000000007
print(total)
print(square(total))
print(square(square(square(total))))
