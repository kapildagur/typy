# requirement: LIB-01, DAT-05
# expect: runs
low = chr(0xDFFF)
print(repr('\ud800'), repr(low + 'x'), len(repr(low)))
