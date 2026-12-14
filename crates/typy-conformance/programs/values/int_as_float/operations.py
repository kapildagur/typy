# requirement: TYP-11, EXP-02, EXP-04
# expect: runs
def number(value: float) -> float:
    return value


a = number(7)
b = number(2)
c = number(2.5)
n = 2
print(a + b, a - b, a * b, a / b, a // b, a % b, a ** n, a ** -1, 2 ** b)
print(a + c, c - a, a * c, a / c, a // c, a % c, a ** 2.0, c ** n)
print(a + 1, 1 + a, a * 2.0, -a, +a, abs(number(-3)), abs(number(-0.5)))
print(a == 7, a == 7.0, a != b, a < c, c < a, a <= 7 < 8.0, a == None, a != 'a')
print(number(-8) // 3, number(-8) % 3, number(-8.0) // 3, number(10) ** 20)
print(not number(0), not number(0.0), bool(number(3)), number(0) or number(0.0))
