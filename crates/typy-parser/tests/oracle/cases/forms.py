# Forms the standard library seldom writes.
match x:
    case {None: 1, True: 2, False: 3}:
        pass
try:
    pass
except A,:
    pass
lambda a=1, /, b=2: 0
print(*a if b else c, d)
lambda x: (yield)
def f(*, a=1, b, **c): pass
def f(a, *, b=1, **c,): pass
def f(*a: *b): pass
def f(a, /, *, b): pass
lambda *, a=1, b, **c: 0
lambda a, /, *, b: 0
lambda a, *b, c=1, **d: 0
