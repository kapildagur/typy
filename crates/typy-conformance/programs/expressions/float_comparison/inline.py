# requirement: EXP-06, DAT-02
# expect: runs
nan = 1e400 - 1e400
inf = 1e400
print(nan == nan, nan != nan, nan < 1.0, nan <= 1.0, nan > 1.0, nan >= 1.0)
print(1.5 < 2.5, 2.5 <= 2.5, 1.5 > 2.5, 2.5 >= 1.5, 0.0 == -0.0, 0.1 + 0.2 == 0.3)
print(inf > 1e308, -inf < -1e308, inf == inf, 0.0 < 0.5 < 1.0, 1.0 < 0.5 < 2.0)
print(1.5 == 'a', 'a' != 1.5)
