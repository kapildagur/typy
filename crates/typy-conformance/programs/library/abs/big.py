# requirement: LIB-01, DAT-01
# expect: runs
big = 340282366920938463463374607431768211456
print(abs(big))
print(abs(-big))
print(abs(abs(-big)) == big, abs(big) - big)
