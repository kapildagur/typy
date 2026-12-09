# requirement: LIB-01, STD-07, EXC-24
# expect: runs
def code(text: str) -> int:
    return ord(text)


print(code('a'))
print(code('a longer text than one'))
