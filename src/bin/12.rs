use aoc_2026::*;

fn size() -> Z {
    if DEBUG { 5 } else { 19 }
}

fn enter_via_center(v: Vector2) -> Cell2 {
    if v == v2(1, 0) {
        c2(-1, -(size() / 2))
    } else if v == v2(0, 1) {
        c2(size() / 2, -size())
    } else if v == v2(-1, 0) {
        c2(size(), -(size() / 2))
    } else if v == v2(0, -1) {
        c2(size() / 2, -1)
    } else {
        unreachable!()
    }
}

fn exit_via_center(v: Vector2) -> Cell2 {
    if v == v2(1, 0) {
        c2(size() - 1, -(size() / 2))
    } else if v == v2(0, 1) {
        c2(size() / 2, 0)
    } else if v == v2(-1, 0) {
        c2(size(), -(size() / 2))
    } else if v == v2(0, -1) {
        c2(size() / 2, -1)
    } else {
        unreachable!()
    }
}

type Rooms = FxHashMap<char, (DefaultHashMap<Cell2, char>, DefaultHashMap<Cell2, char>)>;
type Cache = FxHashMap<(char, Vec<Cell2>, usize), Vec<(Vec<Cell2>, usize)>>;

fn reach(
    rooms: &Rooms,
    room: char,
    enter: Vec<Cell2>,
    depth: usize,
    cache: &mut Cache,
) -> Vec<(Vec<Cell2>, usize)> {
    let key = (room, enter.clone(), depth);

    if let Some(res) = cache.get(&key) {
        return res.clone();
    }

    assert!(enter.len() == depth + 1);
    let res = if depth == 0 {
        let map = &rooms[&room].1;
        bfs_reach([enter[0]], |x| x.adj().cii().filter(|x| map[*x] == '.'))
            .filter(|x| x.0 != enter[0] && x.0.adj().ii().any(|x| map[x] == ' '))
            .map(|x| (vec![x.0], x.1))
            .cv()
    } else {
        let map = &rooms[&room].0;

        let b = bounds(map.find(|x| x != ' ').cv());

        dijkstra_reach([enter.clone()], |prev, _| {
            let mut result = vec![];

            let root = prev[0];
            let rest = prev.cii().skip(1).cv();

            for adj in root.adj() {
                if map[adj] == ' ' || map[adj] == '#' {
                    continue;
                }

                let exits = reach(
                    rooms,
                    map[adj],
                    {
                        let mut new_enter: Vec<Cell<2>> = rest.clone();
                        assert!(root.is_aligned_with(adj));
                        assert!(b.contains(new_enter[0]));
                        new_enter[0] += (root - adj) * size();
                        new_enter
                    },
                    depth - 1,
                    cache,
                );
                result.extend(exits.ii().map(|x| ([adj].ii().chain(x.0).cv(), x.1)));
            }

            result
        })
        .map(|x| (x.node, x.total_cost))
        .filter(|x| {
            x.0 != enter
                && Vector2::adj()
                    .ii()
                    .any(|v| x.0.cii().all(|x| map[x + v] == ' '))
        })
        .cv()
    };

    cache.insert(key, res.clone());

    res
}

fn main() {
    let input = load_input();

    let rooms: FxHashMap<_, _> = input
        .split("\n\n\n")
        .map(|line| {
            let [title, template, base] = line.split("\n\n").ca();

            let template = parse_grid(template, |x| x, ' ');
            let base = parse_grid(base, |x| x, ' ');

            let name = title.split('"').cv()[1].chars().next().unwrap();

            (name, (template, base))
        })
        .collect();

    let depth = 9;

    let r = reach(
        &rooms,
        'T',
        [enter_via_center(v2(0, 0).right(1))]
            .ii()
            .chain(vec![exit_via_center(v2(0, 0).right(1)); depth])
            .cv(),
        depth,
        &mut Cache::default(),
    );

    let steps_incl_begin = r
        .iter()
        .find(|x| x.0 == vec![exit_via_center(v2(0, 0).right(1)); depth + 1])
        .unwrap()
        .1;

    cp(steps_incl_begin - 1);
}
