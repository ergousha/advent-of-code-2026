use std::fs;

fn parse_grid(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.bytes().map(|b| b == b'#').collect())
        .collect()
}

/// Counts grid-aligned squares whose four corners are all trees ('#').
fn part1(input: &str) -> u64 {
    let grid = parse_grid(input);
    let h = grid.len();
    let w = if h > 0 { grid[0].len() } else { 0 };
    let mut count = 0u64;

    for r in 0..h {
        for c in 0..w {
            if !grid[r][c] {
                continue;
            }
            let max_d = (h - 1 - r).min(w - 1 - c);
            for d in 1..=max_d {
                if grid[r][c + d] && grid[r + d][c] && grid[r + d][c + d] {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Counts all squares (grid-aligned or rotated) whose four corners are trees ('#').
/// Each square is uniquely identified by its topmost (then leftmost) corner P0 = (r, c)
/// and the clockwise edge vector (dr, dc) with dr >= 0 and dc > 0:
///   P1 = (r + dr,      c + dc)
///   P2 = (r + dr + dc, c + dc - dr)
///   P3 = (r + dc,      c - dr)
fn part2(input: &str) -> u64 {
    let grid = parse_grid(input);
    let h = grid.len() as isize;
    let w = if h > 0 { grid[0].len() as isize } else { 0 };

    let mut trees = Vec::new();
    for r in 0..h {
        for c in 0..w {
            if grid[r as usize][c as usize] {
                trees.push((r, c));
            }
        }
    }

    let mut count = 0u64;
    for &(r0, c0) in &trees {
        for &(r1, c1) in &trees {
            let dr = r1 - r0;
            let dc = c1 - c0;
            if dr < 0 || dc <= 0 {
                continue;
            }
            let r2 = r1 + dc;
            let c2 = c1 - dr;
            let r3 = r0 + dc;
            let c3 = c0 - dr;
            if r2 >= 0 && r2 < h && c2 >= 0 && c2 < w
                && r3 >= 0 && r3 < h && c3 >= 0 && c3 < w
                && grid[r2 as usize][c2 as usize]
                && grid[r3 as usize][c3 as usize]
            {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let ex1_a = "#...#\n.....\n.....\n.....\n#...#";
    let ex1_b = ".#..#\n.....\n.....\n.#..#\n.....";
    let ex1_c = ".....\n.....\n.##..\n.##..\n.....";
    let ex1_d = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
    assert_eq!(part1(ex1_a), 1);
    assert_eq!(part1(ex1_b), 1);
    assert_eq!(part1(ex1_c), 1);
    assert_eq!(part1(ex1_d), 1);

    let ex2_a = "#..#\n.##.\n.##.\n#..#";
    let ex2_b = "#...#\n.....\n..#.#\n.....\n#.#.#";
    let ex2_c = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#";
    let ex2_d = ".##..\n.##.#\n.....\n#.##.\n..##.";
    assert_eq!(part1(ex2_a), 2);
    assert_eq!(part1(ex2_b), 2);
    assert_eq!(part1(ex2_c), 2);
    assert_eq!(part1(ex2_d), 2);

    let ex5 = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
    assert_eq!(part1(ex5), 5);

    let ex30 = "#####\n#####\n#####\n#####\n#####";
    assert_eq!(part1(ex30), 30);

    // Part 2 examples
    assert_eq!(part2(ex1_a), 1);
    assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
    assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
    assert_eq!(part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."), 1);
    assert_eq!(part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"), 6);
    assert_eq!(part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."), 6);
    assert_eq!(part2(ex1_d), 5);
    assert_eq!(part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"), 196);

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
