"""Operators and delimiters (LR 2.5, 2.6)."""

a = b = c = 1
arithmetic = [a + b, a - b, a * b, a ** b, a / b, a // b, a % b, -a, +a]
bitwise = [a & b, a | b, a ^ b, ~a, a << b, a >> b]
comparison = [a < b, a > b, a <= b, a >= b, a == b, a != b, a<b<c]
a += 1; a -= 1; a *= 1; a /= 1; a //= 1; a %= 1; a **= 1
a &= 1; a |= 1; a ^= 1; a <<= 1; a >>= 1
if (n := 10) > 5:
    pass
def function(x: int, *args: int, y: int = 1, **kwargs: int) -> int:
    return x
class Matrix:
    def __matmul__(self, other: "Matrix") -> "Matrix":
        return self
    def __imatmul__(self, other: "Matrix") -> "Matrix":
        return self
m = Matrix()
m = m @ m
m @= m
@staticmethod
def decorated(): ...
sliced = [1, 2, 3][::2], {1: 2}, {3}, (4,), ...
dotted = a.real.imag
