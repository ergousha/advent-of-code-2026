use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

fn parse_graph(input: &str) -> HashMap<u64, Vec<u64>> {
    let mut adj: HashMap<u64, HashSet<u64>> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (lhs, rhs) = line.split_once('-').expect("missing '-'");
        let u: u64 = lhs.parse().expect("invalid node id");
        for part in rhs.split(',') {
            let v: u64 = part.parse().expect("invalid neighbor id");
            adj.entry(u).or_default().insert(v);
            adj.entry(v).or_default().insert(u);
        }
    }
    adj.into_iter()
        .map(|(k, s)| (k, s.into_iter().collect()))
        .collect()
}

fn bfs(adj: &HashMap<u64, Vec<u64>>, start: u64) -> HashMap<u64, usize> {
    let mut dist = HashMap::with_capacity(adj.len());
    let mut queue = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back(start);
    while let Some(u) = queue.pop_front() {
        let d = dist[&u];
        for &v in &adj[&u] {
            if !dist.contains_key(&v) {
                dist.insert(v, d + 1);
                queue.push_back(v);
            }
        }
    }
    dist
}

/// Reconstructs the N x N grid of light IDs from the undirected adjacency graph.
fn reconstruct_grid(adj: &HashMap<u64, Vec<u64>>) -> Vec<Vec<u64>> {
    let total = adj.len();
    let n = (total as f64).sqrt().round() as usize;
    assert_eq!(n * n, total, "vertex count {total} is not a perfect square");

    let mut corners: Vec<u64> = adj
        .iter()
        .filter(|(_, nb)| nb.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    corners.sort();
    assert_eq!(corners.len(), 4, "expected 4 corners, found {}", corners.len());

    let c0 = corners[0];
    let d0 = bfs(adj, c0);
    assert_eq!(d0.len(), total, "graph is not connected");

    // Pick one of the two corners at distance N - 1 from c0 to serve as (0, N - 1).
    let c1 = *corners
        .iter()
        .find(|&&c| d0[&c] == n - 1)
        .expect("no adjacent corner at distance N - 1");
    let d1 = bfs(adj, c1);

    let mut grid = vec![vec![None; n]; n];
    for &id in adj.keys() {
        let a = d0[&id];
        let b = d1[&id];
        assert!((a + b) >= (n - 1) && (a + b - (n - 1)) % 2 == 0);
        let r = (a + b - (n - 1)) / 2;
        let c = (a + (n - 1) - b) / 2;
        assert!(r < n && c < n, "out of bounds ({r}, {c})");
        assert!(grid[r][c].is_none(), "collision at ({r}, {c})");
        grid[r][c] = Some(id);
    }

    let grid: Vec<Vec<u64>> = grid
        .into_iter()
        .map(|row| row.into_iter().map(Option::unwrap).collect())
        .collect();

    // Verify all grid edges match the graph.
    let mut expected_edges = 0usize;
    for r in 0..n {
        for c in 0..n {
            let u = grid[r][c];
            if r + 1 < n {
                assert!(adj[&u].contains(&grid[r + 1][c]));
                expected_edges += 1;
            }
            if c + 1 < n {
                assert!(adj[&u].contains(&grid[r][c + 1]));
                expected_edges += 1;
            }
        }
    }
    let actual_edges: usize = adj.values().map(|v| v.len()).sum::<usize>() / 2;
    assert_eq!(actual_edges, expected_edges, "edge count mismatch");

    grid
}

/// Finds the unique rigid/affine transform mapping grid coordinates of anchors
/// (id1, id2, id3) to their target coordinates, verifies it is an integer isometry,
/// and returns the transformed coordinates of `target_id`.
fn locate_after_aligning(
    grid: &[Vec<u64>],
    anchors: [(u64, (i64, i64)); 3],
    target_id: u64,
) -> (i64, i64) {
    let mut pos: HashMap<u64, (i64, i64)> = HashMap::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            pos.insert(id, (r as i64, c as i64));
        }
    }

    let (r1, c1) = pos[&anchors[0].0];
    let (r2, c2) = pos[&anchors[1].0];
    let (r3, c3) = pos[&anchors[2].0];
    let (x1, y1) = anchors[0].1;
    let (x2, y2) = anchors[1].1;
    let (x3, y3) = anchors[2].1;

    // Solve linear system for (dx, dy) as affine function of (dr, dc) from anchor 1:
    //   a * dr12 + b * dc12 = dx12
    //   a * dr13 + b * dc13 = dx13
    let dr12 = r2 - r1;
    let dc12 = c2 - c1;
    let dr13 = r3 - r1;
    let dc13 = c3 - c1;
    let det = dr12 * dc13 - dc12 * dr13;
    assert_ne!(det, 0, "anchor points are collinear");

    let dx12 = x2 - x1;
    let dx13 = x3 - x1;
    let dy12 = y2 - y1;
    let dy13 = y3 - y1;

    let a_num = dx12 * dc13 - dc12 * dx13;
    let b_num = dr12 * dx13 - dx12 * dr13;
    let c_num = dy12 * dc13 - dc12 * dy13;
    let d_num = dr12 * dy13 - dy12 * dr13;

    let (rt, ct) = pos[&target_id];
    let drt = rt - r1;
    let dct = ct - c1;

    let x_num = a_num * drt + b_num * dct;
    let y_num = c_num * drt + d_num * dct;
    assert_eq!(x_num % det, 0, "non-integer target x");
    assert_eq!(y_num % det, 0, "non-integer target y");

    // Verify orthogonal equal-length basis vectors (rigid motion / similarity).
    let len1_sq = a_num * a_num + c_num * c_num;
    let len2_sq = b_num * b_num + d_num * d_num;
    let dot = a_num * b_num + c_num * d_num;
    assert_eq!(len1_sq, len2_sq, "basis vectors have different lengths");
    assert_eq!(dot, 0, "basis vectors are not orthogonal");

    eprintln!(
        "Transform (det={det}): basis_r=({}/det, {}/det), basis_c=({}/det, {}/det), scale_sq={}/{}",
        a_num, c_num, b_num, d_num, len1_sq, det * det
    );

    (x1 + x_num / det, y1 + y_num / det)
}

fn part1(input: &str) -> u64 {
    let adj = parse_graph(input);
    let grid = reconstruct_grid(&adj);
    let n = grid.len();
    assert!(n % 2 == 1, "grid side {n} is not odd");
    grid[n / 2][n / 2]
}

fn part2(input: &str) -> (i64, i64) {
    let adj = parse_graph(input);
    let grid = reconstruct_grid(&adj);
    locate_after_aligning(&grid, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
}

fn main() {
    let example = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
    assert_eq!(part1(example), 6);
    let ex_grid = reconstruct_grid(&parse_graph(example));
    assert_eq!(
        locate_after_aligning(&ex_grid, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7),
        (12, 22)
    );

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", part1(&input));
    let (x, y) = part2(&input);
    println!("Part 2: {x},{y}");
}
