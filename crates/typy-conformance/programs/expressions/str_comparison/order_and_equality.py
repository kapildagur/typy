# requirement: EXP-06, DAT-05
# expect: runs
def same(left: str, right: str) -> bool:
    return left == right


a = 'apple'
b = 'apples and more than fifteen bytes'
print(a < b, a <= b, a > b, a >= b, a == b, a != b)
print(same(a, 'app' + 'le'), same(a, b), 'b' > 'a', '' < 'a')
print('\xe9' > 'z', '\U0001f600' > '\uffff', 'Z' < 'a')
print(a == 1, 1 == a, a != None, None == a)
print('a' < 'b' < 'c', 'a' < 'c' < 'b')
