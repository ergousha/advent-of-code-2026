use std::fs;

// Direction bits.
const U: u8 = 1;
const R: u8 = 2;
const D: u8 = 4;
const L: u8 = 8;

// The six trace shapes: (symbol, directions, base print time).
const SHAPES: [(u8, u8, u64); 6] = [
    (b'|', U | D, 2),
    (b'-', L | R, 3),
    (b'F', D | R, 5),
    (b'7', D | L, 7),
    (b'L', U | R, 11),
    (b'J', U | L, 13),
];
const ALL: u8 = 0b11_1111;

/// For each cell, a bitset over SHAPES of shapes still possible.
/// Obstructions have an empty set and never connect to anything.
struct Board {
    h: usize,
    w: usize,
    obstacle: Vec<bool>,
    domain: Vec<u8>,
}

fn parse(input: &str) -> Board {
    let rows: Vec<&[u8]> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect();
    let h = rows.len();
    let w = rows[0].len();
    let mut obstacle = vec![false; h * w];
    let mut domain = vec![0u8; h * w];
    for (r, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), w, "ragged row {r}");
        for (c, &ch) in row.iter().enumerate() {
            let i = r * w + c;
            match ch {
                b'#' => obstacle[i] = true,
                b'.' => domain[i] = ALL,
                _ => {
                    let k = SHAPES
                        .iter()
                        .position(|&(s, _, _)| s == ch)
                        .unwrap_or_else(|| panic!("bad tile {:?}", ch as char));
                    domain[i] = 1 << k;
                }
            }
        }
    }
    Board { h, w, obstacle, domain }
}

/// Which connection states (bit0 = "not connected" possible, bit1 = "connected"
/// possible) a cell's domain allows in direction `dir`.
fn side_options(domain: u8, dir: u8) -> u8 {
    let mut opts = 0;
    for (k, &(_, dirs, _)) in SHAPES.iter().enumerate() {
        if domain & (1 << k) != 0 {
            opts |= if dirs & dir != 0 { 2 } else { 1 };
        }
    }
    opts
}

/// Arc-consistency propagation: a shape survives only if, on every side, the
/// neighbor (or edge/obstruction, which can never connect) can agree with it.
fn propagate(b: &mut Board) {
    let dirs = [(U, D, -1isize, 0isize), (R, L, 0, 1), (D, U, 1, 0), (L, R, 0, -1)];
    loop {
        let mut changed = false;
        for r in 0..b.h {
            for c in 0..b.w {
                let i = r * b.w + c;
                if b.obstacle[i] {
                    continue;
                }
                let mut dom = b.domain[i];
                for &(dir, opp, dr, dc) in &dirs {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    let neighbor_opts = if nr < 0 || nc < 0 || nr >= b.h as isize || nc >= b.w as isize {
                        1 // off board: cannot connect
                    } else {
                        let j = nr as usize * b.w + nc as usize;
                        if b.obstacle[j] { 1 } else { side_options(b.domain[j], opp) }
                    };
                    for (k, &(_, sd, _)) in SHAPES.iter().enumerate() {
                        if dom & (1 << k) == 0 {
                            continue;
                        }
                        let need = if sd & dir != 0 { 2 } else { 1 };
                        if neighbor_opts & need == 0 {
                            dom &= !(1 << k);
                        }
                    }
                }
                assert_ne!(dom, 0, "contradiction at ({r}, {c})");
                if dom != b.domain[i] {
                    b.domain[i] = dom;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn print_time(b: &Board) -> u64 {
    let mut total = 0;
    for r in 0..b.h {
        for c in 0..b.w {
            let dom = b.domain[r * b.w + c];
            if dom.count_ones() == 1 {
                let base = SHAPES[dom.trailing_zeros() as usize].2;
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}

fn render(b: &Board) -> String {
    let mut s = String::new();
    for r in 0..b.h {
        for c in 0..b.w {
            let i = r * b.w + c;
            let dom = b.domain[i];
            s.push(if b.obstacle[i] {
                '#'
            } else if dom.count_ones() == 1 {
                SHAPES[dom.trailing_zeros() as usize].0 as char
            } else {
                '.'
            });
        }
        s.push('\n');
    }
    s
}

fn solve(input: &str) -> (u64, String) {
    let mut b = parse(input);
    propagate(&mut b);
    (print_time(&b), render(&b))
}

fn part1(input: &str) -> u64 {
    solve(input).0
}

// ---------------------------------------------------------------------------
// Part 2: every non-obstruction tile must lie on one single closed loop.
// Model each edge between adjacent tiles as Unknown / On / Off, propagate
// degree and no-premature-loop rules, and backtrack when propagation stalls.
// ---------------------------------------------------------------------------

const UNK: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

struct Loop {
    h: usize,
    w: usize,
    obstacle: Vec<bool>,
    total: usize, // number of non-obstruction tiles
    nh: usize,    // number of horizontal edges
}

impl Loop {
    /// Edge in direction `dir` from cell (r, c), or None at the board edge.
    fn edge(&self, r: usize, c: usize, dir: u8) -> Option<usize> {
        match dir {
            U if r > 0 => Some(self.nh + (r - 1) * self.w + c),
            D if r + 1 < self.h => Some(self.nh + r * self.w + c),
            L if c > 0 => Some(r * (self.w - 1) + c - 1),
            R if c + 1 < self.w => Some(r * (self.w - 1) + c),
            _ => None,
        }
    }

    fn neighbor(&self, r: usize, c: usize, dir: u8) -> (usize, usize) {
        match dir {
            U => (r - 1, c),
            D => (r + 1, c),
            L => (r, c - 1),
            _ => (r, c + 1),
        }
    }

    /// Directions of edges currently On at a cell.
    fn on_dirs(&self, e: &[u8], r: usize, c: usize) -> u8 {
        [U, R, D, L]
            .into_iter()
            .filter(|&d| self.edge(r, c, d).map_or(false, |i| e[i] == ON))
            .fold(0, |a, d| a | d)
    }

    /// Propagates to a fixpoint. Returns false on contradiction.
    fn propagate(&self, e: &mut [u8]) -> bool {
        loop {
            let mut changed = false;

            // Degree rule: every tile has exactly two On edges.
            for r in 0..self.h {
                for c in 0..self.w {
                    if self.obstacle[r * self.w + c] {
                        continue;
                    }
                    let (mut on, mut unk) = (0, 0);
                    for d in [U, R, D, L] {
                        if let Some(i) = self.edge(r, c, d) {
                            match e[i] {
                                ON => on += 1,
                                UNK => unk += 1,
                                _ => {}
                            }
                        }
                    }
                    if on > 2 || on + unk < 2 {
                        return false;
                    }
                    if unk > 0 && (on == 2 || on + unk == 2) {
                        let fill = if on == 2 { OFF } else { ON };
                        for d in [U, R, D, L] {
                            if let Some(i) = self.edge(r, c, d) {
                                if e[i] == UNK {
                                    e[i] = fill;
                                }
                            }
                        }
                        changed = true;
                    }
                }
            }

            // Loop rule: walk every path of On edges. If its two ends are
            // adjacent, joining them is only allowed when it covers every tile.
            let mut seen = vec![false; self.h * self.w];
            for r in 0..self.h {
                for c in 0..self.w {
                    let idx = r * self.w + c;
                    if seen[idx] || self.obstacle[idx] {
                        continue;
                    }
                    let deg = self.on_dirs(e, r, c).count_ones();
                    if deg != 1 {
                        continue;
                    }
                    // Walk from this endpoint to the other one.
                    let (mut cr, mut cc, mut came) = (r, c, 0u8);
                    let mut len = 1;
                    seen[idx] = true;
                    loop {
                        let out = self.on_dirs(e, cr, cc) & !came;
                        if out == 0 {
                            break;
                        }
                        let (nr, nc) = self.neighbor(cr, cc, out);
                        came = match out { U => D, D => U, L => R, _ => L };
                        cr = nr;
                        cc = nc;
                        seen[cr * self.w + cc] = true;
                        len += 1;
                    }
                    // Ends are (r, c) and (cr, cc); check for an edge joining them.
                    for d in [U, R, D, L] {
                        if let Some(i) = self.edge(r, c, d) {
                            if e[i] == UNK && self.neighbor(r, c, d) == (cr, cc) {
                                e[i] = if len == self.total { ON } else { OFF };
                                changed = true;
                            }
                        }
                    }
                }
            }
            // Any closed cycle left unvisited must be the full loop.
            for r in 0..self.h {
                for c in 0..self.w {
                    let idx = r * self.w + c;
                    if seen[idx] || self.obstacle[idx] || self.on_dirs(e, r, c).count_ones() != 2 {
                        continue;
                    }
                    let (mut cr, mut cc, mut came) = (r, c, 0u8);
                    let mut len = 0;
                    let mut closed = false;
                    loop {
                        seen[cr * self.w + cc] = true;
                        len += 1;
                        let dirs = self.on_dirs(e, cr, cc);
                        let out = dirs & !came;
                        let out = if came == 0 { out & out.wrapping_neg() } else { out };
                        if out == 0 || out.count_ones() != 1 {
                            break;
                        }
                        let (nr, nc) = self.neighbor(cr, cc, out);
                        came = match out { U => D, D => U, L => R, _ => L };
                        if (nr, nc) == (r, c) {
                            closed = true;
                            break;
                        }
                        if seen[nr * self.w + nc] {
                            break;
                        }
                        cr = nr;
                        cc = nc;
                    }
                    if closed && len < self.total {
                        return false;
                    }
                }
            }

            if !changed {
                return true;
            }
        }
    }

    /// Depth-first search; collects up to `limit` complete solutions.
    fn search(&self, mut e: Vec<u8>, out: &mut Vec<Vec<u8>>, limit: usize) {
        if out.len() >= limit || !self.propagate(&mut e) {
            return;
        }
        match e.iter().position(|&x| x == UNK) {
            None => out.push(e),
            Some(i) => {
                let mut on = e.clone();
                on[i] = ON;
                self.search(on, out, limit);
                e[i] = OFF;
                self.search(e, out, limit);
            }
        }
    }
}

/// Returns (print time, rendered board, number of solutions found, max 2).
fn solve_loop(input: &str) -> (u64, String, usize) {
    let b = parse(input);
    let (h, w) = (b.h, b.w);
    let nh = h * (w - 1);
    let lp = Loop {
        h,
        w,
        total: b.obstacle.iter().filter(|&&o| !o).count(),
        obstacle: b.obstacle.clone(),
        nh,
    };
    let mut e = vec![UNK; nh + (h - 1) * w];

    // Seed with obstructions and the shapes already printed on the board.
    for r in 0..h {
        for c in 0..w {
            let i = r * w + c;
            let fixed: Option<u8> = if b.obstacle[i] {
                Some(0)
            } else if b.domain[i].count_ones() == 1 {
                Some(SHAPES[b.domain[i].trailing_zeros() as usize].1)
            } else {
                None
            };
            if let Some(dirs) = fixed {
                for d in [U, R, D, L] {
                    let want = if dirs & d != 0 { ON } else { OFF };
                    match lp.edge(r, c, d) {
                        Some(k) => {
                            assert!(e[k] == UNK || e[k] == want, "conflict at ({r}, {c})");
                            e[k] = want;
                        }
                        None => assert_eq!(want, OFF, "trace leaves the board at ({r}, {c})"),
                    }
                }
            }
        }
    }

    let mut sols = Vec::new();
    lp.search(e, &mut sols, 2);
    assert!(!sols.is_empty(), "no single-loop solution exists");
    let e = &sols[0];

    let mut total = 0u64;
    let mut grid = String::new();
    for r in 0..h {
        for c in 0..w {
            if b.obstacle[r * w + c] {
                grid.push('#');
                continue;
            }
            let dirs = lp.on_dirs(e, r, c);
            let &(sym, _, base) = SHAPES.iter().find(|s| s.1 == dirs).expect("invalid shape");
            grid.push(sym as char);
            total += base * (1 + r as u64 + 1000 * c as u64);
        }
        grid.push('\n');
    }
    (total, grid, sols.len())
}

fn main() {
    let ex1 = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    let (t, g) = solve(ex1);
    assert_eq!(g, "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n");
    assert_eq!(t, 290521);

    assert_eq!(part1("F-7\n|#|\nL-J"), 50104);

    let ex3 = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    let (t, g) = solve(ex3);
    assert_eq!(
        g,
        "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J\n"
    );
    assert_eq!(t, 1853455);

    // Part 2 examples (both must have exactly one solution).
    let (t, g, n) = solve_loop(ex1);
    assert_eq!(n, 1);
    assert_eq!(g, "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ\n");
    assert_eq!(t, 662985);
    let (t, g, n) = solve_loop(ex3);
    assert_eq!(n, 1);
    assert_eq!(
        g,
        "F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\nF--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J\n"
    );
    assert_eq!(t, 2663193);

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", part1(&input));
    let (t, _, n) = solve_loop(&input);
    eprintln!("Part 2 solutions found (max 2): {n}");
    println!("Part 2: {t}");
}
