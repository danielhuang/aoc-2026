use aoc_2026::*;

fn main() {
    let input = load_input();

    let mut total_part1 = 1;
    let mut total_part2 = 1;

    for region in input.split("\n\n") {
        let grid = parse_grid(region, |x| x, '#');

        let mut region_cost = 0;

        let robots = grid.findv('@');

        let dist_from_end: HashMap<_, _> = bfs_reach(grid.findv('S'), |prev| {
            prev.adj().cii().filter(|x| grid[*x] != '#')
        })
        .collect();

        total_part1 *= robots.cii().map(|robot| dist_from_end[&robot]).sumi();

        let (_, cost) = astar(
            [robots],
            |prevs| {
                Vector2::adj()
                    .map(|v| {
                        prevs
                            .cii()
                            .map(|prev| {
                                let new = prev + v;
                                if grid[new] == '.' || grid[new] == 'S' || grid[new] == '@' {
                                    new
                                } else {
                                    prev
                                }
                            })
                            .cv()
                    })
                    .ii()
                    .map(|x| (x, 1))
            },
            |x| x.cii().map(|x| dist_from_end[&x]).max().unwrap(),
            |x| x.cii().all(|x| grid[x] == 'S'),
        )
        .unwrap();

        region_cost += cost;

        total_part2 *= region_cost;
    }

    cp(total_part1);
    cp(total_part2);
}
