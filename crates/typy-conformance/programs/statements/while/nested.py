# requirement: CST-02, SMT-03
# expect: runs
def table(rows: int, columns: int) -> int:
    total = 0
    row = 0
    while row < rows:
        column = 0
        while True:
            if column == columns:
                break
            total = total + row * column
            column = column + 1
        row = row + 1
    return total


print(table(3, 4), table(0, 4), table(5, 0))
