# requirement: LIB-01, DAT-05
# expect: runs
word = 'x' * 20
print(str(), str(7), str(-18446744073709551616), str(True), str(False), str(None))
print(str('caf\xe9'), str(object=5), str(word), str(word) == word, str(str(3)))
print(str(12) + str(34), len(str(10 ** 30)), str(1 < 2) + str(print()))
