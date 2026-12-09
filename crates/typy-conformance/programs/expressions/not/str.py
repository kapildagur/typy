# requirement: EXP-10, DAT-05
# expect: runs
def blank(text: str) -> bool:
    return not text


print(blank(''), blank('a'), blank('a text of more than fifteen bytes'))
