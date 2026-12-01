"""t-strings (LR 2.5.8, PEP 750)."""

name, value, width = 'x', 3.5, 10
templates = [t"Hello {name}", T'{value!r:>{width}}', t"""{name=}
{value:.2f}""", tr"\d{name}", Rt'{{literal}}{name}', t"{t'{name}'}", t"", t"{f'{name}'}"]
