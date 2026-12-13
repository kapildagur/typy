# requirement: LIB-01, STD-07
# expect: runs
def parsed(text: str) -> float:
    return float(text)


print(parsed('1.5'), parsed('\t2\n'))
print(parsed('1__0'))
