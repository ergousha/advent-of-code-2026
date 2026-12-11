use std::fs;

struct Params {
    seed: String,
    start: usize, // 1-indexed
    len: usize,
}

fn parse(input: &str) -> Params {
    let mut seed = None;
    let mut start = None;
    let mut len = None;
    for line in input.lines() {
        if let Some(v) = line.strip_prefix("Seed: ") {
            seed = Some(v.trim().to_string());
        } else if let Some(v) = line.strip_prefix("Password start: ") {
            start = Some(v.trim().parse().unwrap());
        } else if let Some(v) = line.strip_prefix("Password length: ") {
            len = Some(v.trim().parse().unwrap());
        }
    }
    Params { seed: seed.unwrap(), start: start.unwrap(), len: len.unwrap() }
}

/// Extends the seed step by step: on step N, append the N letters starting at
/// the Nth letter (1-indexed), reversed. Stops once `target_len` letters exist.
fn extend(seed: &str, target_len: usize) -> Vec<u8> {
    let mut s: Vec<u8> = seed.as_bytes().to_vec();
    let mut n = 1usize;
    while s.len() < target_len {
        let chunk: Vec<u8> = s[n - 1..2 * n - 1].iter().rev().copied().collect();
        s.extend_from_slice(&chunk);
        n += 1;
    }
    s
}

fn part1(input: &str) -> String {
    let p = parse(input);
    let end = p.start - 1 + p.len;
    let s = extend(&p.seed, end);
    String::from_utf8(s[p.start - 1..end].to_vec()).unwrap()
}

/// Returns the letter at 0-based position `p` without building the string.
/// After step k the length is L(k) = L0 + k(k+1)/2. Step N writes positions
/// [L(N-1), L(N)), and the j-th appended letter copies position 2N-2-j.
/// Each lookup maps p (~N^2/2) to a position below 2N, so it shrinks fast.
fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let l0 = seed.len() as u64;
    let len_after = |k: u64| l0 + k * (k + 1) / 2;
    while p >= l0 {
        // Smallest N with L(N) > p.
        let (mut lo, mut hi) = (1u64, 1u64);
        while len_after(hi) <= p {
            hi *= 2;
        }
        while lo < hi {
            let mid = (lo + hi) / 2;
            if len_after(mid) > p {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let n = lo;
        let j = p - len_after(n - 1);
        p = 2 * n - 2 - j;
    }
    seed[p as usize]
}

fn password_at(seed: &str, start: u64, len: u64) -> String {
    let seed = seed.as_bytes();
    (0..len).map(|i| char_at(seed, start - 1 + i) as char).collect()
}

fn part2(input: &str) -> String {
    let p = parse(input);
    password_at(&p.seed, p.start as u64 + 100_000_000_000_000, p.len as u64)
}

fn main() {
    let example = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";
    assert_eq!(part1(example), "dceacbed");
    // The direct lookup must agree with brute-force construction.
    let built = extend("spwrnjck", 200_000);
    for (i, &c) in built.iter().enumerate() {
        assert_eq!(char_at(b"spwrnjck", i as u64), c, "mismatch at {i}");
    }
    assert_eq!(password_at("abcde", 60, 8), "dceacbed");
    assert_eq!(part2(example), "edebcaac");
    assert_eq!(
        String::from_utf8(extend("abcde", 71)).unwrap(),
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
    );

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
