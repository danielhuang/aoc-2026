use aoc_2026::*;

fn main() {
    let input = load_input();
    let input = input.ints();
    let f = freqs(input.iter().copied());

    let mut nums = input.iter().copied().cset().cv();
    nums.sort_by_key(|x| Reverse(f[x]));

    for part2 in [false, true] {
        if part2 {
            nums.reverse();
        }

        cp(nums[0] * nums[1] * nums[2]);
    }
}
