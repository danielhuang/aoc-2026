use aoc_2026::*;

fn main() {
    let input = load_input();

    let buttons = input
        .split_whitespace()
        .map(|x| {
            x.strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap()
                .tos()
        })
        .cv();

    let mut reachable = FxHashSet::default();
    reachable.insert(0);

    for part2 in [false, true] {
        let n = if part2 { 1000000 } else { 3 };
        for _ in 0..n {
            let prev_len = reachable.len();
            let mut new = vec![];
            for prev in reachable.cii() {
                for button in buttons.cii() {
                    if button.starts_with("/") {
                        let div = button.ints()[0];
                        new.push(prev / div);
                    } else if button.starts_with("*") {
                        let div = button.ints()[0];
                        new.push(prev * div);
                    } else if button.contains("->") {
                        let [from, to] = button.replace("->", " ").ints().ca();
                        new.push(prev.tos().replace(&from.tos(), &to.tos()).int());
                    } else if button == "oct" {
                        new.push(format!("{prev:o}").int());
                    } else if button == "bksp" {
                        let mut n = prev.tos();
                        n.pop();
                        if n.is_empty() {
                            new.push(0);
                        } else {
                            new.push(n.int());
                        }
                    } else {
                        new.push(format!("{prev}{}", button.int()).int());
                    }
                }
            }

            if part2 {
                new.retain(|x| x.tos().len() <= 4);
            }

            reachable.extend(new);

            if part2 && reachable.len() == prev_len {
                break;
            }
        }

        cp(reachable.cii().sumi());
    }
}
