use std::fs;

/// Minimum repeating instruction length (period) that matches all known colors in `barcode`.
fn min_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    let n = bytes.len();
    let known: Vec<(usize, u8)> = bytes
        .iter()
        .enumerate()
        .filter(|&(_, &b)| b != b'?')
        .map(|(i, &b)| (i, b))
        .collect();
    if known.len() <= 1 {
        return 1;
    }

    let mut seen_color = vec![0u8; n];
    let mut seen_gen = vec![0usize; n];

    for p in 1..=n {
        let mut ok = true;
        for &(i, c) in &known {
            let r = i % p;
            if seen_gen[r] != p {
                seen_gen[r] = p;
                seen_color[r] = c;
            } else if seen_color[r] != c {
                ok = false;
                break;
            }
        }
        if ok {
            return p;
        }
    }
    n
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(min_instructions)
        .sum()
}

fn part2(input: &str) -> usize {
    let combined: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    min_instructions(&combined)
}

fn main() {
    assert_eq!(min_instructions("rgbrgbrgbr"), 3);
    assert_eq!(min_instructions("?rv"), 2);
    assert_eq!(min_instructions("o??v???y"), 5);
    assert_eq!(min_instructions("??bg?v??"), 4);
    assert_eq!(min_instructions("??b?????"), 1);
    assert_eq!(min_instructions("???"), 1);

    let example1 = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
    assert_eq!(part1(example1), 16);

    let example2 = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    assert_eq!(part2(example2), 16);

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
