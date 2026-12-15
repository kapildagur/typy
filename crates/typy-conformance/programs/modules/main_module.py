# requirement: STD-08
# expect: runs
def name() -> str:
    return __name__


print("first")
print(__name__)
if __name__ == "__main__":
    print("run as the main module")
print(name() == __name__)
__name__ = "renamed"
print(name())
print("last")
