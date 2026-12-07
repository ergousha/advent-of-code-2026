use std::collections::HashSet;
use std::fs;

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(token: &str) -> Self {
        let inner = token
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or_else(|| panic!("invalid button token: {token:?}"));
        if inner == "oct" {
            Button::Oct
        } else if inner == "bksp" {
            Button::Bksp
        } else if let Some(rest) = inner.strip_prefix('*') {
            Button::Mul(rest.parse().expect("invalid mul operand"))
        } else if let Some(rest) = inner.strip_prefix('/') {
            Button::Div(rest.parse().expect("invalid div operand"))
        } else if let Some((a, b)) = inner.split_once("->") {
            Button::Replace(a.to_string(), b.to_string())
        } else {
            // Verify numeric
            let _: u128 = inner.parse().expect("invalid append operand");
            Button::Append(inner.to_string())
        }
    }

    fn apply(&self, val: u128) -> u128 {
        match self {
            Button::Append(s) => {
                if val == 0 {
                    s.parse().unwrap()
                } else {
                    format!("{val}{s}").parse().unwrap()
                }
            }
            Button::Mul(a) => val.checked_mul(*a).expect("u128 overflow in mul"),
            Button::Div(a) => val / a,
            Button::Replace(a, b) => val.to_string().replace(a.as_str(), b.as_str()).parse().unwrap(),
            Button::Oct => format!("{val:o}").parse().unwrap(),
            Button::Bksp => val / 10,
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::parse).collect()
}

fn reachable_within(buttons: &[Button], max_presses: usize) -> HashSet<u128> {
    let mut visited = HashSet::new();
    let mut frontier = vec![0u128];
    visited.insert(0u128);

    for _ in 0..max_presses {
        let mut next = Vec::new();
        for &val in &frontier {
            for btn in buttons {
                let nv = btn.apply(val);
                if visited.insert(nv) {
                    next.push(nv);
                }
            }
        }
        frontier = next;
    }
    visited
}

fn part1(input: &str) -> u128 {
    let buttons = parse_buttons(input);
    reachable_within(&buttons, 3).into_iter().sum()
}

/// All numbers reachable in any number of presses, ignoring transitions > 9999.
fn part2(input: &str) -> u128 {
    let buttons = parse_buttons(input);
    let mut visited = [false; 10_000];
    let mut queue = std::collections::VecDeque::new();
    visited[0] = true;
    queue.push_back(0u128);

    while let Some(val) = queue.pop_front() {
        for btn in &buttons {
            let nv = btn.apply(val);
            if nv <= 9999 && !visited[nv as usize] {
                visited[nv as usize] = true;
                queue.push_back(nv);
            }
        }
    }

    visited
        .iter()
        .enumerate()
        .filter_map(|(i, &v)| v.then_some(i as u128))
        .sum()
}

fn main() {
    let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part1(example), 4268);
    assert_eq!(part2(example), 35332647);

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
