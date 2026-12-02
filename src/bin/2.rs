use aoc_2026::*;

fn color(x: char) -> usize {
    match x {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn farthest(f: [usize; 6], i: usize) -> usize {
    let i = i % 6;
    if f == [0; 6] {
        0
    } else {
        (0..6)
            .filter(|&color_i| f[color_i] != 0)
            .map(|color_i| {
                let mut total_traveled = 0;
                let mut new_f = f;
                let repeats = new_f[color_i];
                let mut i = i;
                let mut i2 = i;

                for _ in 0..repeats {
                    i2 += 1;
                    while i2 % 6 != color_i {
                        i2 += 1;
                    }
                    let traveled = i2 - i;
                    new_f[color_i] -= 1;
                    total_traveled += traveled;
                    i = i2;
                }

                farthest(new_f, i2) + total_traveled
            })
            .max()
            .unwrap_or(0)
    }
}

fn main() {
    let input = load_input();

    let mut i = 0;

    let mut f = [0; 6];

    for c in input.trim().chars() {
        f[color(c)] += 1;
        i += 1;
        while i % 6 != color(c) {
            i += 1;
        }
    }

    cp(i);

    cp(farthest(f, 0))
}
