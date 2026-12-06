use aoc_2026::*;
use num::integer::Roots;

fn main() {
    let input = load_input();

    let mut conns: DefaultHashMap<i128, HashSet<i128>> = DefaultHashMap::new(HashSet::default());

    for line in input.lines() {
        let [a, b] = line.split('-').ca();
        let a = a.int();
        let b = b.ints();

        for b in b {
            conns[a].insert(b);
            conns[b].insert(a);
        }
    }

    let corners = conns.find(|x| x.len() == 2).cv();

    let reach = bfs_reach(corners.iter().copied(), |prev| conns[*prev].iter().copied()).cv();

    cp(reach.last().unwrap().0);

    let pos_1 = if DEBUG { c2(11, 20) } else { c2(47, 30) };
    let pos_2 = if DEBUG { c2(10, 22) } else { c2(29, 59) };
    let pos_3 = if DEBUG { c2(12, 20) } else { c2(56, 35) };

    let dimension = conns.len().sqrt();

    for topleft in corners.iter().copied() {
        let opposite_corner = bfs_reach([topleft], |prev| conns[*prev].iter().copied())
            .cv()
            .last()
            .copied()
            .unwrap()
            .0;

        for other_corner in corners
            .iter()
            .copied()
            .filter(|&x| x != topleft && x != opposite_corner)
        {
            let distances: HashMap<_, _> =
                bfs_reach([other_corner], |prev| conns[*prev].iter().copied()).collect();

            for down in Vector2::adj() {
                for right in [down.turn_left(), down.turn_right()] {
                    let mut offset_grid = HashMap::new();
                    offset_grid.insert(topleft, c2(0, 0));

                    let traverse = bfs_reach([topleft], |prev| {
                        conns[*prev].iter().copied().sorted_by_key(|x| distances[x])
                    })
                    .cv();
                    let mut traverse = traverse.into_iter().map(|x| x.0);

                    for diag_i in 0..(dimension * 2) {
                        for diag_j in 0..=diag_i {
                            let x = diag_i - diag_j;
                            let y = diag_j;
                            if y >= dimension || x >= dimension {
                                continue;
                            }
                            let pos = c2(0, 0) + down * x.int() + right * y.int();
                            offset_grid.insert(traverse.next().unwrap(), pos);
                        }
                    }

                    let offset = offset_grid[&1] - pos_1;
                    let offset2 = offset_grid[&2] - pos_2;
                    if offset != offset2 {
                        continue;
                    }
                    assert!(offset_grid[&3] - pos_3 == offset);

                    let to_find = if DEBUG { 7 } else { 2026 };
                    let found = offset_grid.cii().find(|x| x.0 == to_find).unwrap().1 - offset;
                    cp(found.inner().ii().join(","));

                    return;
                }
            }
        }
    }
}
