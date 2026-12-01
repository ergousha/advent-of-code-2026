use std::collections::HashMap;
use std::fs;

/// Returns (id, count) pairs sorted by count descending, then by ID ascending.
fn counts_sorted(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: u64 = line.parse().expect("invalid ID");
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut sorted: Vec<(u64, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    sorted
}

/// Multiplies the IDs of the first three entries, warning on ties at the cutoff.
fn product_of_top3(list: &[(u64, usize)], label: &str) -> u64 {
    if list.len() > 3 && list[2].1 == list[3].1 {
        eprintln!("Warning ({label}): tie at the cutoff, count {}", list[2].1);
    }
    for (id, count) in list.iter().take(3) {
        eprintln!("{label}: ID {id} appears {count} times");
    }
    list.iter().take(3).map(|(id, _)| id).product()
}

fn part1(input: &str) -> u64 {
    product_of_top3(&counts_sorted(input), "most common")
}

fn part2(input: &str) -> u64 {
    let mut list = counts_sorted(input);
    list.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    product_of_top3(&list, "least common")
}

fn main() {
    let example = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
    assert_eq!(part1(example), 186276);
    assert_eq!(part2(example), 193050);

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
