# requirement: DAT-03, DIA-12
# expect: refused TY7000
def twice(value: int) -> int:
    return value + value


print(twice(True))
