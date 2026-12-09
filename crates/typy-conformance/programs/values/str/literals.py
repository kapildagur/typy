# requirement: DAT-05, LIB-01
# expect: runs
print('')
print('a', "b", 'fifteen bytes!!', 'sixteen bytes!!!')
print('a longer text that lives on the heap and is never freed')
print('caf\xe9', '\u20ac', '\U0001f600', 'tab\there', 'line\nbreak')
print('quote \'single\' and "double"', r'raw \n stays')
print('implicit ' 'concatenation', end='|')
print()
