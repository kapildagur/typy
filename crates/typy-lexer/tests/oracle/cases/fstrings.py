"""f-strings (LR 2.4.3, PEP 701)."""

who, nationality, number, width, precision = 'nobody', 'Spanish', 14.3, 20, 7
items = {'x': 2}
fields = [f'{who.title()} expects the {nationality} Inquisition!', f"{{...}}", f"{{{who}}}",
          f"}}{{", f"a{{b}}c{who}d{{"]
conversions = [f"{who!r}", f"{who!s:>10}", f"{who!a}", f"{number=}", f"{ number = }",
               f"{number = :.2f}", f"{who=!r:^20}"]
specs = [f'{number:20.7f}', f'{number:{width}.{precision}f}', f'{number:{width:05}}',
         f"{number:%H:%M}", f"{number:}", f"{number!r:}", f"{number:{width}{precision}}"]
expressions = [f"{items["x"]}", f'{items['x']}', f"{'\n'.join(['a', 'b'])}",
               f"{(lambda: 1)()}", f"{(half := 1/2)}", f"{number != 1}", f"{number == 1}",
               f"{ {'a': 1}['a'] }", f"{[1, 2][0:1]}", f"{number if number else 0}",
               f"{f'{f"{f'{number}'}"}'}", f"{who:{f'{width}'}}"]
nested_lines = [f"{
    who
}", f"""{
    who  # a comment inside a field
}""", f'''first
second {who}
third''', f"""{who:
}"""]
raw = [rf"\d{who}\{{", fr'C:\Users\{who}', Rf"{who}\N", fR'\N{who}']
named = [f"\N{BULLET} {who}", f"\N{LATIN SMALL LETTER A}{{\N{BULLET}}}"]
quotes = [f"'{who}'", f'"{who}"', f"""'"{who}"'""", f'''a''b{who}''']
empty = [f"", f'', f"""""", f'''''']
