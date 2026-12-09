# requirement: LIB-01, DAT-05
# expect: runs
text = ''
for code in range(65, 75):
    text = text + chr(code)
print(text, chr(233), chr(0x20ac), chr(0x1f600), chr(0x10ffff) == '\U0010ffff')
print(len(chr(0xd800)), ord(chr(0xdfff)), chr(97) * 3)
