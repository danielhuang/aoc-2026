use aoc_2026::*;

fn main() {
    let input = load_input();

    let grid = parse_grid(&input, |x| x, '.');

    let points = grid.findv('#').cv();

    let mut count1 = 0;
    let mut count2 = 0;

    for a in points.iter().copied() {
        for b in points.iter().copied() {
            if a != b {
                let a_to_b = b - a;
                let down = a_to_b.turn_right();
                let c = a + down;
                let d = b + down;
                if [a, b, c, d].iter().all(|x| grid[x] == '#') {
                    if a.is_aligned_with(b) {
                        count1 += 1;
                    }

                    count2 += 1;
                }
            }
        }
    }

    cp(count1 / 4);
    cp(count2 / 4);
}
