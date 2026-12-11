use std::fs;

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(i128),     // acc = acc + X
    SubFrom(i128), // acc = X - acc
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    Always,
    Lt(i128), // if acc < Y
    Gt(i128), // if acc > Y
}

#[derive(Debug, Clone, Copy)]
struct Instr {
    op: Op,
    cond: Cond,
}

fn parse(input: &str) -> Vec<Instr> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (body, cond) = match line.split_once(" if ") {
                Some((b, c)) => (b, Some(c)),
                None => (line, None),
            };
            let rhs = body.strip_prefix("acc = ").unwrap_or_else(|| panic!("bad line {line:?}"));
            let op = if let Some(x) = rhs.strip_prefix("acc + ") {
                Op::Add(x.parse().unwrap())
            } else if let Some(x) = rhs.strip_suffix(" - acc") {
                Op::SubFrom(x.parse().unwrap())
            } else {
                panic!("bad instruction {line:?}");
            };
            let cond = match cond {
                None => Cond::Always,
                Some(c) => {
                    if let Some(y) = c.strip_prefix("acc < ") {
                        Cond::Lt(y.parse().unwrap())
                    } else if let Some(y) = c.strip_prefix("acc > ") {
                        Cond::Gt(y.parse().unwrap())
                    } else {
                        panic!("bad condition {line:?}");
                    }
                }
            };
            Instr { op, cond }
        })
        .collect()
}

fn run(prog: &[Instr], mut acc: i128) -> i128 {
    for ins in prog {
        let active = match ins.cond {
            Cond::Always => true,
            Cond::Lt(y) => acc < y,
            Cond::Gt(y) => acc > y,
        };
        if active {
            acc = match ins.op {
                Op::Add(x) => acc + x,
                Op::SubFrom(x) => x - acc,
            };
        }
    }
    acc
}

fn part1(input: &str) -> i128 {
    run(&parse(input), 2026)
}

/// Stand-in for "unbounded"; far beyond any constant in the input.
const BIG: i128 = 1_000_000_000_000_000_000_000_000_000;

fn part2(input: &str) -> i128 {
    let prog = parse(input);
    preimage_intervals(&prog, 2026).iter().map(|&(a, b)| b - a + 1).sum()
}

/// The set of inputs x with run(prog, x) == target, as sorted disjoint
/// inclusive intervals, found by walking the program backwards.
///
/// For a set S of values after an instruction, the values before it are
///   {u : condition false at u, and u in S}
///   union {u : condition true at u, and op(u) in S}.
/// Conditions are rays and ops are +/-1 affine bijections, so both parts of
/// an interval stay intervals. Distinct outputs have disjoint preimages
/// (the program is a function), so summing interval lengths counts exactly.
fn preimage_intervals(prog: &[Instr], target: i128) -> Vec<(i128, i128)> {
    // Inclusive x-range where the condition is true / false (None = empty).
    let ray = |c: Cond, want: bool| -> Option<(i128, i128)> {
        match (c, want) {
            (Cond::Always, true) => Some((-BIG, BIG)),
            (Cond::Always, false) => None,
            (Cond::Lt(y), true) => Some((-BIG, y - 1)),
            (Cond::Lt(y), false) => Some((y, BIG)),
            (Cond::Gt(y), true) => Some((y + 1, BIG)),
            (Cond::Gt(y), false) => Some((-BIG, y)),
        }
    };
    let clip = |a: i128, b: i128, r: Option<(i128, i128)>| {
        r.and_then(|(lo, hi)| {
            let (a, b) = (a.max(lo), b.min(hi));
            (a <= b).then_some((a, b))
        })
    };

    let mut set = vec![(target, target)];
    for ins in prog.iter().rev() {
        let (t, f) = (ray(ins.cond, true), ray(ins.cond, false));
        let mut prev = Vec::with_capacity(set.len() * 2);
        for &(a, b) in &set {
            if let Some(iv) = clip(a, b, f) {
                prev.push(iv);
            }
            let (pa, pb) = match ins.op {
                Op::Add(x) => (a - x, b - x),
                Op::SubFrom(x) => (x - b, x - a),
            };
            if let Some(iv) = clip(pa, pb, t) {
                prev.push(iv);
            }
        }
        prev.sort();
        // Merge touching intervals; overlap would mean a double count.
        let mut merged: Vec<(i128, i128)> = Vec::with_capacity(prev.len());
        for (a, b) in prev {
            if let Some(last) = merged.last_mut() {
                assert!(a > last.1, "overlapping preimages");
                if a == last.1 + 1 {
                    last.1 = b;
                    continue;
                }
            }
            merged.push((a, b));
        }
        set = merged;
    }
    assert!(
        set.iter().all(|&(a, b)| a > -BIG / 2 && b < BIG / 2),
        "preimage reaches the artificial bound (infinitely many solutions)"
    );
    set
}

const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

fn main() {
    assert_eq!(part1(EXAMPLE), 3545);

    let ex_prog = parse(EXAMPLE);
    let expected: Vec<i128> = vec![
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455, 456,
        459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497, 498, 503,
        504, 507,
    ];
    let ex_iv: Vec<i128> = preimage_intervals(&ex_prog, 2026)
        .into_iter()
        .flat_map(|(a, b)| a..=b)
        .collect();
    assert_eq!(ex_iv, expected);
    assert_eq!(part2(EXAMPLE), 40);
    // Brute-force cross-check of the example on a wide window.
    let brute: Vec<i128> = (-200_000..200_000).filter(|&x| run(&ex_prog, x) == 2026).collect();
    assert_eq!(brute, expected);

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    let prog = parse(&input);
    // Cross-check on the real input: interval result vs brute force on a
    // window around the low end of the first solution interval.
    let ivs = preimage_intervals(&prog, 2026);
    let (first_lo, _) = ivs[0];
    let (wlo, whi) = (first_lo - 1_000_000, first_lo + 1_000_000);
    let brute = (wlo..whi).filter(|&x| run(&prog, x) == 2026).count() as i128;
    let fast: i128 = ivs
        .iter()
        .map(|&(a, b)| (b.min(whi - 1) - a.max(wlo) + 1).max(0))
        .sum();
    assert_eq!(brute, fast, "window cross-check failed");
    // Also spot-check the edges of every interval.
    for &(a, b) in &ivs {
        assert_eq!(run(&prog, a), 2026);
        assert_eq!(run(&prog, b), 2026);
        assert_ne!(run(&prog, a - 1), 2026, "interval should start at {a}");
        assert_ne!(run(&prog, b + 1), 2026, "interval should end at {b}");
    }
    eprintln!("{} intervals; window check {brute} == {fast}", ivs.len());

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
