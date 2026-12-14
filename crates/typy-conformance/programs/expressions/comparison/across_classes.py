# requirement: EXP-06, EXP-02
# expect: runs
def nothing() -> None:
    return None


def half() -> float:
    return 0.5


text = 'ab' * 9
print(half() == None, None != half(), 1 == None, None != 7, None == None, None != None)
print(nothing() == nothing(), text == None, None == text, 2 ** 70 != None, 'a' == 1)
print(half() == 0.5 == None, None == None != 1)
