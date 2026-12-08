# requirement: CST-02, SMT-03
# expect: runs
def pairs(rows: int) -> int:
    total = 0
    for row in range(rows):
        for column in range(row):
            if column == 3:
                break
            total = total + row * column
        else:
            continue
        break
    return total


def table(rows: int, columns: int) -> int:
    total = 0
    for row in range(rows):
        column = 0
        while column < columns:
            total = total + row * column
            column = column + 1
    return total


print(pairs(3), pairs(6), table(3, 4), table(0, 4))
