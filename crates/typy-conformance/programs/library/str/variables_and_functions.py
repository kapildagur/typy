# requirement: LIB-01, FUN-01
# expect: runs
def labelled(name: str, count: int) -> str:
    return name + '=' + str(count)


big = 2 ** 100
text = str(big)
print(labelled('small', 3), labelled('big', big), len(text), text[0], text[-1])
for i in range(3):
    print(labelled('i' * 20, i), str(i == 1))
