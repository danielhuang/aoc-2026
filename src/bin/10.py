INPUT_S = """
#########################################################################
#@....#@....#@....#@#...#@....#@....#@....#@..#.#@....#@#...#@....#@....#
#.#.#.#####.#.###.#.#.#######.###.#.#.###.###.#.#.###.#.###.#.#########.#
#.#.#.#...#.#...#.#...#.#.....#...#.#.#.#.#.#...#...#.#.....#.#...#.....#
#.#.#.#.#.#.#####.#.###.#####.#.###.#.#.###.###.#.###.#.#####.#.###.#####
#.#.#S#.#..S#....S#....S#....S#...#S#....S#....S#.#..S#....S#....S#....S#
#########################################################################
"""

INPUT = INPUT_S.strip().splitlines()

N_ROBOTS = INPUT_S.count("@")

from z3 import *

# def Int(name):
#     return BitVec(name, 32)


robots_start_x = [Int(f"robot{i}_step0_x") for i in range(N_ROBOTS)]
robots_start_y = [Int(f"robot{i}_step0_y") for i in range(N_ROBOTS)]

ROBOTS = []

allowed = set()
for y in range(len(INPUT)):
    for x in range(len(INPUT[0])):
        if INPUT[y][x] in ".@S":
            allowed.add((x, y))
        if INPUT[y][x] == "@":
            ROBOTS.append((x, y))

print(ROBOTS, N_ROBOTS)
assert len(ROBOTS) == N_ROBOTS

good_steps = 25
bad_steps = 0

while good_steps > bad_steps + 1:
    steps = (good_steps + bad_steps) // 2

    solver = Solver()

    for i, (x, y) in enumerate(ROBOTS):
        solver.add(robots_start_x[i] == x)
        solver.add(robots_start_y[i] == y)
        solver.add(Int(f"robot{i}_step{steps}_x") == x + 4)
        solver.add(Int(f"robot{i}_step{steps}_y") == y + 4)

    for step in range(steps):
        dx = Int(f"dx_{step}")
        dy = Int(f"dy_{step}")

        solver.add(-1 <= dx)
        solver.add(dx <= 1)
        solver.add(-1 <= dy)
        solver.add(dy <= 1)
        solver.add(Or(dx == 0, dy == 0))

        robots = [
            (Int(f"robot{i}_step{step + 1}_x"), Int(f"robot{i}_step{step + 1}_y"))
            for i in range(N_ROBOTS)
        ]
        prev_robots = [
            (Int(f"robot{i}_step{step}_x"), Int(f"robot{i}_step{step}_y"))
            for i in range(N_ROBOTS)
        ]

        for i, ((x, y), (x_prev, y_prev)) in enumerate(zip(robots, prev_robots)):
            is_move_possible = Or(
                And(x_prev + dx == allowed_x, y_prev + dy == allowed_y)
                for allowed_x, allowed_y in allowed
            )
            solver.add(
                Or(
                    And(
                        is_move_possible,
                        x_prev + dx == x,
                        y_prev + dy == y,
                    ),
                    And(
                        Not(is_move_possible),
                        x_prev == x,
                        y_prev == y,
                    ),
                )
            )

    print(steps, solver.check())
    if solver.check() == sat:
        # print(solver.model())
        print(steps, "steps")
        print(
            [
                [solver.model()[Int(f"dx_{step}")], solver.model()[Int(f"dy_{step}")]]
                for step in range(steps)
            ]
        )
        good_steps = steps
    else:
        bad_steps = steps

print(good_steps)
