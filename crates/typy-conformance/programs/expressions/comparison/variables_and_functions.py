# requirement: EXP-06, FUN-01
# expect: runs
def less(left: int, right: int) -> bool:
    return left < right


def same(left: int, right: int) -> bool:
    return left == right


total = 18446744073709551616
flag = less(1, total)
print(flag, less(total, 1), same(total, total * 1), same(3, 4))
ordered: bool = total - 1 < total
print(ordered, 7 >= 7)
