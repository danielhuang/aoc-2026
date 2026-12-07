use aoc_2026::*;

fn main() {
    let input = load_input();

    let mut known = HashMap::new();

    loop {
        let len = known.len();
        for line in input.lines() {
            let [to_find, clue] = line.split(" is ").ca();

            if clue.contains("at") {
                let [x, y] = clue.ints().ca();
                known.insert(to_find, c2(x, y));
            } else if clue.contains("from") {
                let [x, y] = clue.ints().ca();
                let from = clue.split(" ").cii().last().unwrap();
                let diff = v2(x, y);
                if let Some(&from) = known.get(from) {
                    known.insert(to_find, from + diff);
                }
                if let Some(&to_find) = known.get(to_find) {
                    known.insert(from, to_find - diff);
                }
            } else {
                assert!(clue.contains("between"));
                let [a, _, c] = clue.split(" ").cii().rev().take(3).ca();

                for (a, c) in [(a, c), (c, a)] {
                    let b = to_find;

                    if let (Some(&a), Some(&c)) = (known.get(a), known.get(c)) {
                        let midpoint = (a.vector() + c.vector()) / 2;
                        known.insert(to_find, midpoint.cell());
                    }

                    if let (Some(&a), Some(&b)) = (known.get(a), known.get(b)) {
                        let dist = b - a;
                        known.insert(c, a + dist * 2);
                    }
                }
            }
        }
        if known.len() == len {
            break;
        }
    }

    cp(known["SHOVEL"].inner().cii().join(","));
}
