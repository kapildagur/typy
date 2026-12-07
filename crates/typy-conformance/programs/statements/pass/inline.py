# requirement: SMT-03
# expect: runs
def nothing() -> None:
    pass


count = 2
if count > 1:
    pass
else:
    print(0)
nothing()
pass
print(count)
