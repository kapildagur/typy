# Literals as the keys of a mapping pattern: a complex number, an f-string and a t-string.
match x:
    case {1 + 2j: a, f"b": c, t"d": e}:
        pass
t"""{x = \
}"""
f"""{x = \
}"""
t"""{x = \
  }"""
t"""{x\
= }"""
