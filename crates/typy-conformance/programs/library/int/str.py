# requirement: LIB-01, DAT-01
# expect: runs
def parsed(text: str) -> int:
    return int(text)


print(parsed('12'), parsed(' -7 '), parsed('+0'), parsed('-0'), parsed('1_000'))
print(int('\u0661\u0662'), int('\xa012\u2003'), int('\t\n\x0b\x0c\r5 '), int('\uff19'))
print(int('0x1f', 16), int('0x_1f', 16), int('1f', 16), int('0b101', 0), int('000', 0))
print(int('0_0', 0), int('z', 36), int('Z', base=36), int('0o17', 8), int('0X1F', 0))
print(int('-0x_1', 0), int('\u0660x1f', 16), int('9' * 40), int('-' + '7' * 25, 8))
print(int('f' * 40, 16), int('1' * 70, 2), int('v' * 30, 32), int('z' * 20, 36))
print(len(str(int('1' * 4300))), int('f' * 2000, 16) % 1000000007)
