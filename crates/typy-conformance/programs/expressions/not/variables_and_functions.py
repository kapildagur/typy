# requirement: EXP-10, FUN-01
# expect: runs
def empty(count: int) -> bool:
    return not count


done = not empty(3)
while not done:
    done = True
print(empty(0), empty(4611686018427387904), done)
