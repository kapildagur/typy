# requirement: DAT-02, FUN-01
# expect: runs
def flipped(value: float) -> float:
    return -value


def chosen(flag: bool) -> float:
    if flag:
        result = 2.5
    else:
        result = -0.0
    return result


total = 0.5
total = flipped(total)
print(total, flipped(total), chosen(True), chosen(False), abs(flipped(1e300)))
for i in range(3):
    total = flipped(total)
print(total, str(total) == '0.5')
