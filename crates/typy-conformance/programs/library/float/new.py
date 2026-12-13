# requirement: LIB-01, DAT-02
# expect: runs
def parsed(text: str) -> float:
    return float(text)


n = 7
print(float(), float(n), float(-3), float(2 ** 53 + 1), float(10 ** 308), float(1.5))
print(parsed('1.5'), parsed(' -2.5e-3 '), parsed('1_000.000_1'), parsed('\u0661.\u0665'))
print(parsed('\xa01e3\u2003'), parsed('.5'), parsed('5.'), parsed('-0'), parsed('1e400'))
print(parsed('-Infinity'), parsed('iNf'), parsed('+nan'), parsed('-nan'), parsed('1e-400'))
print(parsed('0.1'), parsed('2.2250738585072011e-308'), parsed('9007199254740993'))
print(parsed('1.00000000000000011102230246251565404236316680908203125'))
print(parsed('1.00000000000000011102230246251565404236316680908203126'))
print(parsed('7' * 400 + 'e-400'), len(str(parsed('1' * 70))))
