# requirement: DAT-03, FUN-01
# expect: runs
def same(flag: bool) -> bool:
    return flag


print(same(True), same(False))
