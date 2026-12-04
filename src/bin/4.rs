use aoc_2026::*;

fn main() {
    let input = load_input();

    for input in [input.lines(), input.replace("\n", "").lines()] {
        let mut total = 0;

        for line in input {
            let line = line.as_bytes();
            let mut min = line.len();
            for len in 1..=line.len() {
                let mut template = vec![None; len];
                let mut good = true;
                for i in 0..line.len() {
                    if line[i] != b'?' {
                        if let Some(expected) = template[i % len] {
                            if expected != line[i] {
                                good = false;
                                break;
                            }
                        } else {
                            template[i % len] = Some(line[i]);
                        }
                    }
                }
                if good {
                    min = len;
                    break;
                }
            }
            total += min;
        }

        cp(total);
    }
}
