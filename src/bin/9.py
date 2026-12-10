from collections import defaultdict, deque
from functools import cache
from pathlib import Path

from ortools.sat.python import cp_model

model = cp_model.CpModel()
solver = cp_model.CpSolver()

INPUT = Path("target/9.input.txt").read_text()
# INPUT = Path("src/bin/9.sample.txt").read_text()

KINDS = "|-F7LJ#"


def to_kind(char):
    if char not in KINDS:
        print(char)
    return KINDS.index(char)


ROWS = len(INPUT.splitlines())
COLS = len(INPUT.splitlines()[0])

n_circuits = ROWS * COLS - INPUT.count("#")

GRID = defaultdict(dict)

DIST = defaultdict(dict)
ROOT = {}


def MyInt(name):
    return model.new_int_var(0, len(KINDS) - 1, name)


def Int(name):
    # Each predecessor step visits a distinct pipe before reaching distance zero.
    return model.new_int_var(-2, n_circuits - 1, name)


def equals(var, value):
    literal = model.new_bool_var(f"{var.name}_is_{value}")
    model.add(var == value).only_enforce_if(literal)
    model.add(var != value).only_enforce_if(~literal)
    return literal


@cache
def is_parent(r, c, neighbor):
    nr, nc = neighbor
    var = model.new_bool_var(f"{r}_{c}_to_{nr}_{nc}")
    model.add(DIST[r][c] == DIST[nr][nc] + 1).only_enforce_if(var)
    return var


def need_parent(r, c, char, pipe, first, second):
    if char not in (".", pipe):
        return
    rule = model.add_bool_or(
        ROOT[r, c], is_parent(r, c, first), is_parent(r, c, second)
    )
    if char == ".":
        rule.only_enforce_if(equals(GRID[r][c], to_kind(pipe)))


def require_neighbor(kind, my_kinds, other, other_kinds):
    model.add_forbidden_assignments(
        [kind, other],
        [
            (to_kind(a), to_kind(b))
            for a in my_kinds
            for b in KINDS
            if b not in other_kinds
        ],
    )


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
    model.add(GRID[r][c] == to_kind("#"))
    DIST[r][c] = Int(f"DIST_r{r}c{c}")
    model.add(DIST[r][c] == -2)


for r, row in enumerate(INPUT.splitlines()):
    for c, col in enumerate(row):
        kind = GRID[r][c]
        ROOT[r, c] = equals(DIST[r][c], 0)

        if col != ".":
            model.add(kind == to_kind(col))

        if col == ".":
            model.add(kind != to_kind("#"))

        if col == "#":
            model.add(DIST[r][c] == -2)

        if col != "#":
            model.add(DIST[r][c] >= 0)

            need_parent(r, c, col, "F", (r + 1, c), (r, c + 1))
            need_parent(r, c, col, "|", (r + 1, c), (r - 1, c))
            need_parent(r, c, col, "-", (r, c + 1), (r, c - 1))
            need_parent(r, c, col, "7", (r + 1, c), (r, c - 1))
            need_parent(r, c, col, "L", (r - 1, c), (r, c + 1))
            need_parent(r, c, col, "J", (r - 1, c), (r, c - 1))

        require_neighbor(kind, "F|7", GRID[r + 1][c], "|JL")
        require_neighbor(kind, "-FL", GRID[r][c + 1], "-J7")
        require_neighbor(kind, "|LJ", GRID[r - 1][c], "|F7")
        require_neighbor(kind, "-J7", GRID[r][c - 1], "-FL")

    print(r, ROWS)

model.add_exactly_one(ROOT.values())

print("solving")

while True:
    status = solver.solve(model)
    print(status)
    assert status in [cp_model.OPTIMAL, cp_model.FEASIBLE]

    seen = {(0, 0)}
    pending = deque([(0, 0)])

    while pending:
        r, c = pending.popleft()
        kind_i = solver.value(GRID[r][c])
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

    ans = 0

    for r in range(ROWS):
        line = ""
        for c in range(COLS):
            line += str(solver.value(DIST[r][c]))
        print(line)
    print()

    print("amount", len(seen), n_circuits)
    print(ans)

    if len(seen) == n_circuits:
        break

    print("BAD, trying again")

    grid_vars = [GRID[r][c] for r in range(ROWS) for c in range(COLS)]
    exact = [solver.value(kind) for kind in grid_vars]
    model.add_forbidden_assignments(grid_vars, [exact])

ans = 0
for r in range(ROWS):
    line = ""
    for c in range(COLS):
        kind_i = solver.value(GRID[r][c])
        line += KINDS[kind_i]

        base = [2, 3, 5, 7, 11, 13, 0][kind_i]
        multiplier = 1000 * c + r + 1

        ans += base * multiplier
    print(line)
print(ans)
