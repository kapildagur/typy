# requirement: DIA-12
# expect: refused TY7000
def outer() -> None:
    def inner() -> None:
        print(1)
