"""Numeric literals (LR 2.4.5 to 2.4.7)."""

integers = [0, 00, 0_0, 7, 2147483647, 100_000_000, 0x_ff, 0XDEAD_BEEF, 0o17, 0O7_7, 0b1, 0B1_0]
floats = [3.14, 10., .001, 1e100, 3.14e-10, 0e0, 3.14_15_93, 1_0.0_1e1_0, 09.5, 00.5, 1.e5, 1E+5]
imaginary = [3.14j, 10.j, 10j, .001j, 1e100j, 3.14e-10j, 3.14_15_93j, 09j, 0J]
attributes = [1 .real, 1.0.real, 0x1.real, (1).imag]
keywords_after_numbers = [1if True else 2, 0x1for _ in ()]
comparisons = [1in [1], 1is 1, 1 or 2, 1and 2, 1 if 1else 2]
