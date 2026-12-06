# requirement: FUN-01, SMT-01
# expect: runs
base = 40 + 18446744073709551615


def get() -> int:
    return base


print(get())
