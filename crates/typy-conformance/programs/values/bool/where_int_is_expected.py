# requirement: TYP-46, TYP-45, DAT-19
# expect: runs
def twice(value: int) -> int:
    return value + value


def same(value: int) -> int:
    return value


def scale(value: float) -> float:
    return value


def yes() -> int:
    return True


x: int = True
y: float = False
z = same(True)
w = same(4)
print(x, y, z, w, twice(True), yes(), scale(True), scale(2), scale(0.5))
print(x + 1, x * 2.5, -x, +x, abs(x), x == 1, x < 2, y < x, not y, x & 1, x & z)
print(int(x), float(x), int(y), float(True), int(True), abs(True), min(True, 2), max(x, 0.5))
a = True if w else 3
b = 3 if not w else False
c = True and 7
print(a, b, c, str(x), repr(y), 'ab'[x])
for i in range(True):
    print('once', i)
