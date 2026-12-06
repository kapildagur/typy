# requirement: EXP-06, DAT-01
# expect: runs
largest = 4611686018427387903
smallest = -4611686018427387904
print(smallest < largest, largest < smallest, largest == largest, smallest != smallest)
print(largest + 1 > largest, largest < largest + 1, largest + 1 == largest)
print(smallest - 1 < smallest, smallest >= smallest - 1, smallest - 1 != smallest)
print(-smallest > largest, -smallest == largest + 1)
