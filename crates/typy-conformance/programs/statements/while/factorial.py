# requirement: CST-02, DAT-01
# expect: runs
def factorial(n: int) -> int:
    result = 1
    while n > 1:
        result = result * n
        n = n - 1
    return result


print(factorial(5), factorial(25), factorial(40))
