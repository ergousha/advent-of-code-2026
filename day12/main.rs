use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;

// Door sides: Up, Down, Left, Right.
const U: usize = 0;
const D: usize = 1;
const L: usize = 2;
const R: usize = 3;
const OPP: [usize; 4] = [D, U, R, L];

/// dist[a][b] = steps from door a to door b inside a room/block (None = unreachable).
type Mat = [[Option<u64>; 4]; 4];

struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

fn parse(input: &str) -> HashMap<u8, Room> {
    let input = input.replace("\r\n", "\n");
    let mut rooms = HashMap::new();
    let mut parts = input.split("Room \"").skip(1);
    while let Some(chunk) = parts.next() {
        let name = chunk.as_bytes()[0];
        let body = chunk.splitn(2, ":\n").nth(1).expect("missing room body");
        let grids: Vec<Vec<Vec<u8>>> = body
            .split("\n\n")
            .map(|g| g.lines().filter(|l| !l.is_empty()).map(|l| l.as_bytes().to_vec()).collect::<Vec<_>>())
            .filter(|g| !g.is_empty())
            .collect();
        assert_eq!(grids.len(), 2, "room {} needs two diagrams", name as char);
        rooms.insert(name, Room { recursive: grids[0].clone(), mundane: grids[1].clone() });
    }
    rooms
}

/// Door tile of a mundane room on each side; all doors sit at the side centre.
fn door(n: usize, side: usize) -> (usize, usize) {
    let c = n / 2;
    [(0, c), (n - 1, c), (c, 0), (c, n - 1)][side]
}

/// Door-to-door distances inside a mundane room, by BFS over empty tiles.
fn mundane_matrix(m: &[Vec<u8>]) -> Mat {
    let n = m.len();
    for (r, row) in m.iter().enumerate() {
        assert_eq!(row.len(), n, "mundane diagram must be square");
        for (c, &ch) in row.iter().enumerate() {
            let on_edge = r == 0 || c == 0 || r == n - 1 || c == n - 1;
            let is_door = (0..4).any(|s| door(n, s) == (r, c));
            if on_edge {
                assert_eq!(ch == b'.', is_door, "edge openings must be exactly the four centre doors");
            }
        }
    }
    let mut mat = [[None; 4]; 4];
    for a in 0..4 {
        let mut dist = vec![vec![u64::MAX; n]; n];
        let (sr, sc) = door(n, a);
        dist[sr][sc] = 0;
        let mut q = VecDeque::from([(sr, sc)]);
        while let Some((r, c)) = q.pop_front() {
            for (nr, nc) in [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)] {
                if nr < n && nc < n && m[nr][nc] == b'.' && dist[nr][nc] == u64::MAX {
                    dist[nr][nc] = dist[r][c] + 1;
                    q.push_back((nr, nc));
                }
            }
        }
        for b in 0..4 {
            let (r, c) = door(n, b);
            mat[a][b] = (dist[r][c] != u64::MAX).then_some(dist[r][c]);
        }
    }
    mat
}

/// A block (or mundane room) seen from outside: its usable boundary openings
/// and the distances between them. A port is (side, offset along that side,
/// measured in rooms). Openings that cannot reach any other opening of the
/// block are dropped: a path entering through one could never leave again,
/// and the start/end of the overall path are boundary openings themselves.
#[derive(Clone)]
struct Block {
    ports: Vec<(usize, u64)>,
    dist: Vec<Vec<Option<u64>>>,
}

fn mundane_block(m: &[Vec<u8>]) -> Block {
    let mat = mundane_matrix(m);
    let live: Vec<usize> = (0..4).filter(|&a| (0..4).any(|b| b != a && mat[a][b].is_some())).collect();
    Block {
        ports: live.iter().map(|&s| (s, 0)).collect(),
        dist: live.iter().map(|&a| live.iter().map(|&b| mat[a][b]).collect()).collect(),
    }
}

/// Builds a block from an n x n recursive diagram whose cells are sub-blocks
/// with side length `sub_len` rooms. Facing openings of adjacent sub-blocks
/// (same side offset) are one step apart.
fn compose(grid: &[Vec<u8>], sub: &HashMap<u8, Block>, sub_len: u64) -> Block {
    let n = grid.len();
    // Node ids for every live port of every cell.
    let mut base = vec![0usize; n * n + 1];
    for r in 0..n {
        for c in 0..n {
            base[r * n + c + 1] = base[r * n + c] + sub[&grid[r][c]].ports.len();
        }
    }
    let total = base[n * n];
    let cell_of = |id: usize| {
        let k = base.partition_point(|&b| b <= id) - 1;
        (k / n, k % n, id - base[k])
    };
    // Lookup: (cell, side, offset) -> node id.
    let mut lookup: HashMap<(usize, usize, u64), usize> = HashMap::new();
    for r in 0..n {
        for c in 0..n {
            for (i, &(s, off)) in sub[&grid[r][c]].ports.iter().enumerate() {
                lookup.insert((r * n + c, s, off), base[r * n + c] + i);
            }
        }
    }

    // The new block's boundary openings.
    let mut outer: Vec<(usize, (usize, u64))> = Vec::new();
    for id in 0..total {
        let (r, c, i) = cell_of(id);
        let (s, off) = sub[&grid[r][c]].ports[i];
        let along = |k: usize| k as u64 * sub_len + off;
        match s {
            U if r == 0 => outer.push((id, (U, along(c)))),
            D if r == n - 1 => outer.push((id, (D, along(c)))),
            L if c == 0 => outer.push((id, (L, along(r)))),
            R if c == n - 1 => outer.push((id, (R, along(r)))),
            _ => {}
        }
    }

    let mut rows: Vec<Vec<Option<u64>>> = Vec::with_capacity(outer.len());
    let mut dist = vec![u64::MAX; total];
    for &(src, _) in &outer {
        dist.iter_mut().for_each(|d| *d = u64::MAX);
        dist[src] = 0;
        let mut pq = BinaryHeap::from([Reverse((0u64, src))]);
        while let Some(Reverse((d, id))) = pq.pop() {
            if d != dist[id] {
                continue;
            }
            let (r, c, i) = cell_of(id);
            let b = &sub[&grid[r][c]];
            for (j, w) in b.dist[i].iter().enumerate() {
                if let (true, Some(w)) = (j != i, w) {
                    let nid = base[r * n + c] + j;
                    if d + w < dist[nid] {
                        dist[nid] = d + w;
                        pq.push(Reverse((d + w, nid)));
                    }
                }
            }
            let (s, off) = b.ports[i];
            let (nr, nc) = match s {
                U => (r.wrapping_sub(1), c),
                D => (r + 1, c),
                L => (r, c.wrapping_sub(1)),
                _ => (r, c + 1),
            };
            if nr < n && nc < n {
                if let Some(&nid) = lookup.get(&(nr * n + nc, OPP[s], off)) {
                    if d + 1 < dist[nid] {
                        dist[nid] = d + 1;
                        pq.push(Reverse((d + 1, nid)));
                    }
                }
            }
        }
        rows.push(outer.iter().map(|&(t, _)| (dist[t] != u64::MAX).then_some(dist[t])).collect());
    }

    // Keep only openings that reach some other opening.
    let keep: Vec<usize> = (0..outer.len())
        .filter(|&a| (0..outer.len()).any(|b| b != a && rows[a][b].is_some()))
        .collect();
    Block {
        ports: keep.iter().map(|&a| outer[a].1).collect(),
        dist: keep.iter().map(|&a| keep.iter().map(|&b| rows[a][b]).collect()).collect(),
    }
}

/// Fewest steps from the left edge to the right edge after `expansions`
/// recursive expansions of room T, then deploying everything in mundane mode.
fn solve(input: &str, expansions: usize) -> u64 {
    let rooms = parse(input);
    let n = rooms[&b'T'].recursive.len();
    let mut blocks: HashMap<u8, Block> = rooms.iter().map(|(&k, r)| (k, mundane_block(&r.mundane))).collect();
    // Level 0 = mundane rooms; T with e expansions is a level e + 1 block.
    let mut sub_len = 1u64;
    let mut max_ports = 0;
    for _ in 0..=expansions {
        blocks = rooms.iter().map(|(&k, r)| (k, compose(&r.recursive, &blocks, sub_len))).collect();
        sub_len *= n as u64;
        max_ports = max_ports.max(blocks.values().map(|b| b.ports.len()).max().unwrap());
    }
    eprintln!("expansions {expansions}: at most {max_ports} usable openings per block");
    let t = &blocks[&b'T'];
    let mut best = u64::MAX;
    for (a, &(sa, _)) in t.ports.iter().enumerate() {
        for (b, &(sb, _)) in t.ports.iter().enumerate() {
            if let (L, R, Some(d)) = (sa, sb, t.dist[a][b]) {
                best = best.min(d);
            }
        }
    }
    assert_ne!(best, u64::MAX, "no path from the left edge to the right edge");
    best
}

/// Direct check for small cases: expand the room grid fully and run Dijkstra
/// over every door of every room, starting from all left-edge doors.
fn brute(input: &str, expansions: usize) -> u64 {
    let rooms = parse(input);
    let base: HashMap<u8, Mat> = rooms.iter().map(|(&k, r)| (k, mundane_matrix(&r.mundane))).collect();
    let mut grid = rooms[&b'T'].recursive.clone();
    for _ in 0..expansions {
        let n = rooms[&grid[0][0]].recursive.len();
        let mut next = Vec::new();
        for row in &grid {
            for i in 0..n {
                next.push(row.iter().flat_map(|ch| rooms[ch].recursive[i].iter().copied()).collect::<Vec<u8>>());
            }
        }
        grid = next;
    }
    let n = grid.len();
    let idx = |r: usize, c: usize, s: usize| (r * n + c) * 4 + s;
    let mut dist = vec![u64::MAX; n * n * 4];
    let mut pq = BinaryHeap::new();
    for r in 0..n {
        dist[idx(r, 0, L)] = 0;
        pq.push(Reverse((0u64, r, 0usize, L)));
    }
    while let Some(Reverse((d, r, c, s))) = pq.pop() {
        if d != dist[idx(r, c, s)] {
            continue;
        }
        let m = &base[&grid[r][c]];
        let mut push = |nr: usize, nc: usize, ns: usize, nd: u64, pq: &mut BinaryHeap<_>| {
            if nd < dist[idx(nr, nc, ns)] {
                dist[idx(nr, nc, ns)] = nd;
                pq.push(Reverse((nd, nr, nc, ns)));
            }
        };
        for t in 0..4 {
            if let (true, Some(w)) = (t != s, m[s][t]) {
                push(r, c, t, d + w, &mut pq);
            }
        }
        let (nr, nc) = match s {
            U => (r.wrapping_sub(1), c),
            D => (r + 1, c),
            L => (r, c.wrapping_sub(1)),
            _ => (r, c + 1),
        };
        if nr < n && nc < n {
            push(nr, nc, OPP[s], d + 1, &mut pq);
        }
    }
    (0..n).map(|r| dist[idx(r, n - 1, R)]).min().unwrap()
}

const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##

Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##

Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##

Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

fn main() {
    assert_eq!(solve(EXAMPLE, 0), 40);
    assert_eq!(solve(EXAMPLE, 8), 19472200);
    for e in 0..=2 {
        assert_eq!(solve(EXAMPLE, e), brute(EXAMPLE, e), "example mismatch at {e} expansions");
    }

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    for e in 0..=1 {
        assert_eq!(solve(&input, e), brute(&input, e), "input mismatch at {e} expansions");
    }
    println!("Part 1: {}", solve(&input, 8));
}
