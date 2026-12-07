from pathlib import Path

from z3 import *

INPUT = Path("target/7.input.txt").read_text().splitlines()
# INPUT = Path("src/bin/7.sample.txt").read_text().splitlines()
# print(INPUT)


def var(name):
    return Real(name + "_x"), Real(name + "_y")


def eq(a, b):
    return And(a[0] == b[0], a[1] == b[1])


def coords(line):
    line = line.replace("+", "")
    s = [word for word in line.split() if "," in word][0].split(",")
    print(line, s)
    return [int(x) for x in s]


solver = Solver()
for line in INPUT:
    a = line.split()[0]
    ax, ay = var(a)
    if "is at" in line:
        bx, by = coords(line)
        solver.add(ax == bx)
        solver.add(ay == by)
    if "is between" in line:
        left = line.split()[3]
        right = line.split()[5]
        leftx, lefty = var(left)
        rightx, righty = var(right)
        solver.add(ax * 2 == leftx + rightx)
        solver.add(ay * 2 == lefty + righty)
    if "from" in line:
        diffx, diffy = coords(line)
        b = line.split()[4]
        bx, by = var(b)
        solver.add(ax == bx + diffx)
        solver.add(ay == by + diffy)
    print(line)
    assert solver.check() == sat

print(solver.check())
print(solver.model())
model = solver.model()
print("SHOVEL")
print(model.eval(Real("SHOVEL_x")))
print(model.eval(Real("SHOVEL_y")))
print("X")
print(model.eval(Real("X_x")))
print(model.eval(Real("X_y")))
