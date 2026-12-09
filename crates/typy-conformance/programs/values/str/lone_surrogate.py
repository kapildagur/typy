# requirement: DAT-05, STD-07, EXC-24
# expect: runs
text = 'a\ud800b'
print(len(text), text[0], ord(text[1]), text[2])
print('before', end=' ')
print('ok', text)
