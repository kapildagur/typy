# requirement: DAT-05, TYP-04
# expect: runs
def greet(name: str, greeting: str, first: bool) -> str:
    chosen = greeting
    if first:
        chosen = name
    return chosen


word = 'hello'
longer = 'a text of more than fifteen bytes'
print(word)
word = longer
print(word, greet('caf\xe9', 'x', True), greet('y', longer, False))
