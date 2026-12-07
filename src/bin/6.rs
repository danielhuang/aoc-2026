use aoc_2026::*;
use num::integer::Roots;

fn main() {
    let input = load_input();

    let mut conns: DefaultHashMap<i128, HashSet<i128>> = DefaultHashMap::new(HashSet::default());

    for line in input.lines() {
        let [a, b] = line.split('-').ca();
        let a = a.int();

        for b in b.ints() {
            conns[a].insert(b);
            conns[b].insert(a);
        }
    }

    let corners = conns.find(|x| x.len() == 2).cv();
    assert!(corners.len() == 4);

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
                    offset_grid.insert(topleft, v2(0, 0));

                    let mut traverse = bfs_reach([topleft], |prev| {
                        conns[*prev].iter().copied().sorted_by_key(|x| distances[x])
                    })
                    .map(|x| x.0);

                    for diag_i in 0..(dimension * 2) {
                        for diag_j in 0..=diag_i {
                            let x = diag_i - diag_j;
                            let y = diag_j;
                            if y >= dimension || x >= dimension {
                                continue;
                            }
                            let pos = down * x.int() + right * y.int();
                            offset_grid.insert(traverse.next().unwrap(), pos);
                        }
                    }

                    assert!(traverse.next().is_none());

                    let offset = pos_1 - offset_grid[&1];
                    let offset2 = pos_2 - offset_grid[&2];

                    if offset != offset2 {
                        continue;
                    }

                    assert!(pos_3 - offset_grid[&3] == offset);

                    let to_find = if DEBUG { 7 } else { 2026 };
                    let found = offset_grid.cii().find(|x| x.0 == to_find).unwrap().1 + offset;

                    cp(found.inner().ii().join(","));
                    return;
                }
            }
        }
    }
}
