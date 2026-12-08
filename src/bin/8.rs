use aoc_2026::*;

fn lookup(seed: &[u8], i: usize) -> u8 {
    if i < seed.len() {
        seed[i]
    } else {
        let mut virtual_len = seed.len();
        let mut last_src_start = 0;
        let mut last_src_len = 0;
        let mut last_len = 0;
        for src_i in 0.. {
            if virtual_len > i {
                break;
            }

            let to_copy = src_i + 1;
            last_src_start = src_i;
            last_src_len = to_copy;
            last_len = virtual_len;
            virtual_len += to_copy;
        }
        let offset = i - last_len;
        let offset = last_src_len - offset - 1;
        lookup(seed, last_src_start + offset)
    }
}

fn main() {
    let input = load_input();

    let seed = input.lines().next().unwrap().words()[1].tos();

    let [start, len] = input.uints().ca();

    for add in [0, 100000000000000] {
        let start = start + add;

        cp((start - 1..start + len - 1)
            .map(|i| lookup(seed.as_bytes(), i))
            .map(|x| x as char)
            .cstr());
    }
}
