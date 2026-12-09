# requirement: LIB-01, STD-07
# expect: runs
print(chr(0x10ffff) == '\U0010ffff')
print(chr(0x110000))
