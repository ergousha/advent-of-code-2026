use std::fs;

const COLORS: &str = "roygbv";

fn color_index(c: char) -> usize {
    COLORS.find(c).unwrap_or_else(|| panic!("invalid color: {c:?}"))
}

/// Total distance traveled, starting at a red waypoint (index 0).
/// Moving to the next waypoint of a color is always 1..=6 steps (6 if same color).
fn part1(program: &str) -> u64 {
    let mut pos = 0usize; // position within the 6-color cycle
    let mut total = 0u64;
    for c in program.trim().chars() {
        let target = color_index(c);
        let dist = (target + 6 - pos - 1) % 6 + 1;
        total += dist as u64;
        pos = target;
    }
    total
}

/// Greedy rearrangement: at each step use the remaining instruction that moves
/// the robot furthest. From position `pos`, the same color gives distance 6,
/// the color just before it gives 5, and so on down to the next color (1).
fn part2(program: &str) -> u64 {
    let mut counts = [0usize; 6];
    for c in program.trim().chars() {
        counts[color_index(c)] += 1;
    }

    let mut pos = 0usize;
    let mut total = 0u64;
    let mut remaining: usize = counts.iter().sum();
    while remaining > 0 {
        // Try distances 6, 5, ..., 1 in order; target = pos + dist (mod 6).
        let (target, dist) = (1..=6)
            .rev()
            .map(|d| ((pos + d) % 6, d))
            .find(|&(t, _)| counts[t] > 0)
            .expect("remaining > 0 guarantees a match");
        counts[target] -= 1;
        remaining -= 1;
        total += dist as u64;
        pos = target;
    }
    total
}

fn main() {
    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);

    assert_eq!(part2("rybryb"), 32);
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
