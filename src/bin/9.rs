use aoc_2026::*;

fn to_vector(c: char) -> [Vector2; 2] {
    match c {
        '|' => [v2(0, 1), v2(0, -1)],
        '-' => [v2(1, 0), v2(-1, 0)],
        'F' => [v2(0, -1), v2(1, 0)],
        '7' => [v2(-1, 0), v2(0, -1)],
        'L' => [v2(0, 1), v2(1, 0)],
        'J' => [v2(0, 1), v2(-1, 0)],
        _ => {
            dbg!(c);
            unreachable!()
        }
    }
}

fn from_vector(v: [Vector2; 2]) -> char {
    match [v[0].inner(), v[1].inner()] {
        [[0, 1], [0, -1]] | [[0, -1], [0, 1]] => '|',
        [[1, 0], [-1, 0]] | [[-1, 0], [1, 0]] => '-',
        [[0, -1], [1, 0]] | [[1, 0], [0, -1]] => 'F',
        [[-1, 0], [0, -1]] | [[0, -1], [-1, 0]] => '7',
        [[0, 1], [1, 0]] | [[1, 0], [0, 1]] => 'L',
        [[0, 1], [-1, 0]] | [[-1, 0], [0, 1]] => 'J',
        _ => unreachable!(),
    }
}

fn wants_me(grid: &DefaultHashMap<Cell2, char>, me: Cell2, other: Cell2) -> Option<bool> {
    // dbg!(me, &grid[me]);
    assert!(grid[me] == '.');

    if grid[other] == '#' || grid[other] == ' ' {
        return Some(false);
    }

    if grid[other] == '.' {
        return None;
    }

    let other_wants = to_vector(grid[other]).map(|x| x + other);

    Some(other_wants.contains(&me))
}

fn main() {
    let input = load_input();

    let (mut grid, b) = input.grid(|x| x, ' ');

    loop {
        let old = grid.clone();

        for damaged in grid.findv('.') {
            let adj = Vector2::adj().map(|x| x + damaged);
            for (a, b) in adj.cii().tuple_combinations() {
                let others = adj.cii().filter(|&x| x != a && x != b).cv();
                assert!(others.len() == 2);

                if wants_me(&grid, damaged, a) != Some(false)
                    && wants_me(&grid, damaged, b) != Some(false)
                    && wants_me(&grid, damaged, others[0]) == Some(false)
                    && wants_me(&grid, damaged, others[1]) == Some(false)
                {
                    grid[damaged] = from_vector([a - damaged, b - damaged]);
                    break;
                }

                if wants_me(&grid, damaged, a) == Some(true)
                    && wants_me(&grid, damaged, b) == Some(true)
                {
                    assert!(wants_me(&grid, damaged, others[0]) != Some(true));
                    assert!(wants_me(&grid, damaged, others[1]) != Some(true));
                    grid[damaged] = from_vector([a - damaged, b - damaged]);
                    break;
                }
            }
        }

        Printer::new(grid.clone()).print();

        if grid == old {
            break;
        }
    }

    let cost = grid
        .find(|x| x != '.' && x != '#' && x != ' ')
        .cii()
        .map(|x| {
            let base = match grid[x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => unreachable!(),
            };
            let pos_factor = 1 - x[1] + x[0] * 1000;
            pos_factor * base
        })
        .sumi();

    cp(cost);
}
