from collections import defaultdict, deque
from pathlib import Path

from z3 import *

solver = Solver()

INPUT = Path("target/9.input.txt").read_text()
INPUT = Path("src/bin/9.sample.txt").read_text()

KINDS = "|-F7LJ#"


def to_kind(char):
    if char not in KINDS:
        print(char)
    return KINDS.index(char)


ROWS = len(INPUT.splitlines())
COLS = len(INPUT.splitlines()[0])

GRID = defaultdict(dict)

DIST = defaultdict(dict)


def MyInt(name):
    return BitVec(name, 4)


for r, row in enumerate(INPUT.splitlines()):
    for c, col in enumerate(row):
        kind = MyInt(f"r{r}c{c}")
        GRID[r][c] = kind
        DIST[r][c] = Int(f"DIST_r{r}c{c}")

edges = []

for r in range(ROWS):
    edges.append([r, COLS])
    edges.append([r, -1])
for c in range(COLS):
    edges.append([ROWS, c])
    edges.append([-1, c])

for r, c in edges:
    GRID[r][c] = MyInt(f"r{r}c{c}")
    solver.add(GRID[r][c] == to_kind("#"))
    DIST[r][c] = Int(f"DIST_r{r}c{c}")
    solver.add(DIST[r][c] == -2)


for r, row in enumerate(INPUT.splitlines()):
    for c, col in enumerate(row):
        kind = MyInt(f"r{r}c{c}")
        solver.add(0 <= kind)
        solver.add(kind < len(KINDS))

        if col != ".":
            solver.add(kind == to_kind(col))

        if col == ".":
            solver.add(kind != to_kind("#"))

        if col == "#":
            solver.add(DIST[r][c] == -2)

        if col != "#":
            solver.add(DIST[r][c] >= 0)

            solver.add(
                Implies(
                    kind == to_kind("F"),
                    Or(
                        DIST[r][c] == 0,
                        DIST[r][c] == DIST[r + 1][c] + 1,
                        DIST[r][c] == DIST[r][c + 1] + 1,
                    ),
                )
            )
            solver.add(
                Implies(
                    kind == to_kind("|"),
                    Or(
                        DIST[r][c] == 0,
                        DIST[r][c] == DIST[r + 1][c] + 1,
                        DIST[r][c] == DIST[r - 1][c] + 1,
                    ),
                )
            )
            solver.add(
                Implies(
                    kind == to_kind("-"),
                    Or(
                        DIST[r][c] == 0,
                        DIST[r][c] == DIST[r][c + 1] + 1,
                        DIST[r][c] == DIST[r][c - 1] + 1,
                    ),
                )
            )
            solver.add(
                Implies(
                    kind == to_kind("7"),
                    Or(
                        DIST[r][c] == 0,
                        DIST[r][c] == DIST[r + 1][c] + 1,
                        DIST[r][c] == DIST[r][c - 1] + 1,
                    ),
                )
            )
            solver.add(
                Implies(
                    kind == to_kind("L"),
                    Or(
                        DIST[r][c] == 0,
                        DIST[r][c] == DIST[r - 1][c] + 1,
                        DIST[r][c] == DIST[r][c + 1] + 1,
                    ),
                )
            )
            solver.add(
                Implies(
                    kind == to_kind("J"),
                    Or(
                        DIST[r][c] == 0,
                        DIST[r][c] == DIST[r - 1][c] + 1,
                        DIST[r][c] == DIST[r][c - 1] + 1,
                    ),
                )
            )

        solver.add(
            Implies(
                Or(kind == to_kind("F"), kind == to_kind("|"), kind == to_kind("7")),
                Or(
                    GRID[r + 1][c] == to_kind("|"),
                    GRID[r + 1][c] == to_kind("J"),
                    GRID[r + 1][c] == to_kind("L"),
                ),
            )
        )

        solver.add(
            Implies(
                Or(kind == to_kind("-"), kind == to_kind("F"), kind == to_kind("L")),
                Or(
                    GRID[r][c + 1] == to_kind("-"),
                    GRID[r][c + 1] == to_kind("J"),
                    GRID[r][c + 1] == to_kind("7"),
                ),
            )
        )

        solver.add(
            Implies(
                Or(kind == to_kind("|"), kind == to_kind("L"), kind == to_kind("J")),
                Or(
                    GRID[r - 1][c] == to_kind("|"),
                    GRID[r - 1][c] == to_kind("F"),
                    GRID[r - 1][c] == to_kind("7"),
                ),
            )
        )

        solver.add(
            Implies(
                Or(kind == to_kind("-"), kind == to_kind("J"), kind == to_kind("7")),
                Or(
                    GRID[r][c - 1] == to_kind("-"),
                    GRID[r][c - 1] == to_kind("F"),
                    GRID[r][c - 1] == to_kind("L"),
                ),
            )
        )

        # print(r, c, col)
        # print(r, c, col, solver.check())
    print(r, ROWS)

solver.add(
    Sum(If(DIST[r][c] == 0, 1, 0) for r in range(ROWS) for c in range(COLS)) == 1
)

print("solving")

while True:
    print(solver.check())

    seen = {(0, 0)}
    pending = deque([(0, 0)])

    while pending:
        r, c = pending.popleft()
        kind_i = int(str(solver.model()[GRID[r][c]]))
        kind = KINDS[kind_i]
        conns = []
        if kind == "L":
            conns.append((r - 1, c))
            conns.append((r, c + 1))
        if kind == "F":
            conns.append((r + 1, c))
            conns.append((r, c + 1))
        if kind == "7":
            conns.append((r + 1, c))
            conns.append((r, c - 1))
        if kind == "J":
            conns.append((r - 1, c))
            conns.append((r, c - 1))
        if kind == "|":
            conns.append((r + 1, c))
            conns.append((r - 1, c))
        if kind == "-":
            conns.append((r, c + 1))
            conns.append((r, c - 1))
        for conn in conns:
            if conn not in seen:
                pending.append(conn)
                seen.add(conn)

    seen = {(r, c) for r, c in seen if 0 <= r < ROWS and 0 <= c < COLS}

    # print(seen)

    ans = 0

    n_circuits = ROWS * COLS - INPUT.count("#")

    for r in range(ROWS):
        line = ""
        for c in range(COLS):
            line += str(solver.model()[DIST[r][c]])
        print(line)
    print()

    print("amount", len(seen), n_circuits)
    print(ans)

    if len(seen) == n_circuits:
        break

    print("BAD, trying again")

    exact = []

    for r in range(ROWS):
        line = ""
        for c in range(COLS):
            kind_i = int(str(solver.model()[GRID[r][c]]))
            exact.append(kind_i == GRID[r][c])
    solver.add(Not(And(exact)))

ans = 0
for r in range(ROWS):
    line = ""
    for c in range(COLS):
        kind_i = int(str(solver.model()[GRID[r][c]]))
        line += KINDS[kind_i]

        base = [2, 3, 5, 7, 11, 13, 0][kind_i]
        multiplier = 1000 * c + r + 1

        ans += base * multiplier
    print(line)
print(ans)
