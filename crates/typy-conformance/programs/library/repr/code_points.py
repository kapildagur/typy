# requirement: LIB-01, DAT-05
# expect: runs
def texts(start: int, stop: int, step: int) -> int:
    total = 0
    for code_point in range(start, stop, step):
        text = repr(chr(code_point))
        for index in range(len(text)):
            total = (total * 31 + ord(text[index])) % 1000000007
    return total


print(texts(0, 1024, 1), texts(1024, 1114112, 211))
