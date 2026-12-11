use aoc_2026::*;

fn main() {
    let input = load_input();

    let mut acc = 2026;

    let mut allowed = Intervals::default();
    allowed.add_one(2026);

    for line in input.lines() {
        let ints = line.replace(" - ", "").ints();
        let delta = ints[0];

        let cond = if !line.contains("if") {
            true
        } else {
            let bound = ints[1];

            if line.contains("<") {
                acc < bound
            } else {
                acc > bound
            }
        };

        if cond {
            if line.contains("acc + ") {
                acc += delta;
            } else {
                acc = delta - acc;
            }
        }
    }

    for line in input.lines().rev() {
        let ints = line.replace(" - ", "").ints();
        let delta = ints[0];

        let sat_ranges = if line.contains("acc + ") {
            allowed
                .all_intervals()
                .map(|x| (x.start - delta, x.end - delta))
                .cv()
        } else {
            assert!(line.contains("- acc"));
            allowed
                .all_intervals()
                .map(|x| (delta - x.end + 1, delta - x.start + 1))
                .cv()
        };

        let ranges = if line.contains("if") {
            let unsat_ranges = allowed.all_intervals().map(|x| (x.start, x.end)).cv();

            let bound = ints[1];

            sat_ranges
                .cii()
                .filter_map(|(start, end)| {
                    // dbg!(start, end, bound);
                    if line.contains("<") {
                        if start >= bound {
                            None
                        } else {
                            Some((start, end.min(bound)))
                        }
                    } else {
                        if end <= bound + 1 {
                            None
                        } else {
                            Some((start.max(bound + 1), end))
                        }
                    }
                })
                .chain(unsat_ranges.cii().filter_map(|(start, end)| {
                    if line.contains(">") {
                        let bound = bound + 1;
                        if start >= bound {
                            None
                        } else {
                            Some((start, end.min(bound)))
                        }
                    } else {
                        let bound = bound - 1;
                        if end <= bound + 1 {
                            None
                        } else {
                            Some((start.max(bound + 1), end))
                        }
                    }
                }))
                .cv()
        } else {
            sat_ranges
        };

        allowed = {
            let mut intervals = Intervals::default();
            for range in ranges {
                intervals.add(range.0, range.1);
            }
            intervals
        };
    }

    cp(acc);
    cp(allowed.covered_size())
}
