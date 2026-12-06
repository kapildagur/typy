# requirement: EXP-06, DAT-01
# expect: runs
small = 18446744073709551616
large = 340282366920938463463374607431768211456
print(small < large, large < small, small <= small, large >= small)
print(-small > -large, -large > -small, -small == -small, -small <= -large)
print(small > -large, -small < large, -large != large)
print(small * small == large, small * small != large, small * small < large)
