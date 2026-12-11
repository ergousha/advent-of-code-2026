use std::collections::VecDeque;
use std::fs;

/// BFS distances from (sr, sc) over non-crystal tiles. Other robots are not
/// treated as obstacles; see `min_instructions` for why that is safe.
fn bfs(grid: &[Vec<u8>], sr: usize, sc: usize) -> Vec<Vec<u32>> {
    let (h, w) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![u32::MAX; w]; h];
    let mut q = VecDeque::new();
    dist[sr][sc] = 0;
    q.push_back((sr, sc));
    while let Some((r, c)) = q.pop_front() {
        let d = dist[r][c];
        let nbrs = [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)];
        for (nr, nc) in nbrs {
            if nr < h && nc < w && grid[nr][nc] != b'#' && dist[nr][nc] == u32::MAX {
                dist[nr][nc] = d + 1;
                q.push_back((nr, nc));
            }
        }
    }
    dist
}

/// Fewest instructions to put every robot in its own shelter.
///
/// Robots are interchangeable, so this equals the minimum-cost assignment of
/// robots to shelters by shortest-path distance: whenever a robot's route is
/// blocked by another robot, the two can swap destinations without changing
/// the total. The assignment is solved exactly with a bitmask DP.
fn min_instructions(region: &str) -> u64 {
    let grid: Vec<Vec<u8>> = region.lines().map(|l| l.as_bytes().to_vec()).collect();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            match ch {
                b'@' => robots.push((r, c)),
                b'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }
    assert!(robots.len() <= shelters.len(), "not enough shelters");
    assert!(shelters.len() <= 20, "too many shelters for bitmask DP");

    let cost: Vec<Vec<u64>> = robots
        .iter()
        .map(|&(r, c)| {
            let d = bfs(&grid, r, c);
            shelters
                .iter()
                .map(|&(sr, sc)| {
                    // Walled-off shelters can never be used by this robot.
                    if d[sr][sc] == u32::MAX { INF } else { d[sr][sc] as u64 }
                })
                .collect()
        })
        .collect();

    // dp[mask] = min cost assigning the first popcount(mask) robots to `mask` shelters.
    let s = shelters.len();
    let mut dp = vec![u64::MAX; 1 << s];
    dp[0] = 0;
    for mask in 0..(1usize << s) {
        let i = mask.count_ones() as usize;
        if dp[mask] == u64::MAX || i >= robots.len() {
            continue;
        }
        for j in 0..s {
            if mask & (1 << j) == 0 {
                let next = mask | (1 << j);
                dp[next] = dp[next].min(dp[mask].saturating_add(cost[i][j]));
            }
        }
    }
    let best = (0..(1usize << s))
        .filter(|m| m.count_ones() as usize == robots.len())
        .map(|m| dp[m])
        .min()
        .unwrap();
    assert!(best < INF, "no valid assignment of robots to shelters");
    best
}

const INF: u64 = u64::MAX / 4;

fn regions(input: &str) -> Vec<String> {
    input
        .replace("\r\n", "\n")
        .split("\n\n")
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .collect()
}

fn part1(input: &str) -> u64 {
    regions(input).iter().map(|r| min_instructions(r)).product()
}

/// Broadcast mode: every instruction moves every robot (if it can). Returns the
/// fewest instructions until all robots stand on shelters at the same time.
///
/// Each robot is assumed to live in its own walled-off area with exactly one
/// shelter (checked below), so robots never interact and a joint state is just
/// the tuple of positions. BFS over joint states reachable from the start.
fn broadcast_min(region: &str) -> u64 {
    let grid: Vec<Vec<u8>> = region.lines().map(|l| l.as_bytes().to_vec()).collect();
    let (h, w) = (grid.len(), grid[0].len());

    // Label connected components of open tiles.
    let mut comp = vec![vec![usize::MAX; w]; h];
    let mut comps: Vec<Vec<(usize, usize)>> = Vec::new();
    for r in 0..h {
        for c in 0..w {
            if grid[r][c] == b'#' || comp[r][c] != usize::MAX {
                continue;
            }
            let id = comps.len();
            let mut cells = vec![(r, c)];
            comp[r][c] = id;
            let mut k = 0;
            while k < cells.len() {
                let (y, x) = cells[k];
                k += 1;
                for (ny, nx) in [(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)] {
                    if grid[ny][nx] != b'#' && comp[ny][nx] == usize::MAX {
                        comp[ny][nx] = id;
                        cells.push((ny, nx));
                    }
                }
            }
            comps.push(cells);
        }
    }

    // Per robot: local cell indexing, move table, start and shelter.
    struct Agent {
        moves: Vec<[u32; 4]>, // next local index for U, D, L, R
        start: u32,
        shelter: u32,
    }
    let mut agents = Vec::new();
    for cells in &comps {
        let robots: Vec<_> = cells.iter().filter(|&&(r, c)| grid[r][c] == b'@').collect();
        let shelters: Vec<_> = cells.iter().filter(|&&(r, c)| grid[r][c] == b'S').collect();
        if robots.is_empty() {
            continue;
        }
        assert!(robots.len() == 1 && shelters.len() == 1, "area must hold one robot and one shelter");
        let index: std::collections::HashMap<(usize, usize), u32> =
            cells.iter().enumerate().map(|(i, &p)| (p, i as u32)).collect();
        let moves = cells
            .iter()
            .map(|&(r, c)| {
                let step = |nr: usize, nc: usize| {
                    if grid[nr][nc] == b'#' { index[&(r, c)] } else { index[&(nr, nc)] }
                };
                [step(r - 1, c), step(r + 1, c), step(r, c - 1), step(r, c + 1)]
            })
            .collect();
        agents.push(Agent { moves, start: index[robots[0]], shelter: index[shelters[0]] });
    }

    // Encode a joint state as fixed-width fields in a u128.
    let bits: Vec<u32> = agents
        .iter()
        .map(|a| 32 - (a.moves.len() as u32).leading_zeros())
        .collect();
    assert!(bits.iter().sum::<u32>() <= 128, "state does not fit in u128");
    let encode = |pos: &[u32]| -> u128 {
        let mut s = 0u128;
        for (i, &p) in pos.iter().enumerate() {
            s = (s << bits[i]) | p as u128;
        }
        s
    };

    let start: Vec<u32> = agents.iter().map(|a| a.start).collect();
    let goal: Vec<u32> = agents.iter().map(|a| a.shelter).collect();
    let goal_key = encode(&goal);
    if start == goal {
        return 0;
    }

    // Heuristic: pattern databases. For every group of k robots (k = 3, or
    // fewer if the region has fewer robots), compute the exact number of
    // broadcast instructions needed to get just that group home, for every
    // combination of their positions, via backward BFS from the goal. Any
    // full solution also solves each group, so the max over groups never
    // overestimates, and A* with it returns the true optimum.
    let n = agents.len();
    let k = n.min(3);
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut idx: Vec<usize> = (0..k).collect();
    loop {
        groups.push(idx.clone());
        let mut i = k;
        while i > 0 && idx[i - 1] == n - k + i - 1 {
            i -= 1;
        }
        if i == 0 {
            break;
        }
        idx[i - 1] += 1;
        for j in i..k {
            idx[j] = idx[j - 1] + 1;
        }
    }

    // rev[a][d][q] = cells p of robot a with move(p, d) == q.
    let rev: Vec<Vec<Vec<Vec<u32>>>> = agents
        .iter()
        .map(|a| {
            let mut r = vec![vec![Vec::new(); a.moves.len()]; 4];
            for (p, m) in a.moves.iter().enumerate() {
                for d in 0..4 {
                    r[d][m[d] as usize].push(p as u32);
                }
            }
            r
        })
        .collect();

    const UNREACHABLE: u32 = u32::MAX;
    let tables: Vec<Vec<u32>> = groups
        .iter()
        .map(|g| {
            let sizes: Vec<usize> = g.iter().map(|&a| agents[a].moves.len()).collect();
            let total: usize = sizes.iter().product();
            let flat = |pos: &[u32]| pos.iter().zip(&sizes).fold(0usize, |acc, (&p, &s)| acc * s + p as usize);
            let mut dist = vec![UNREACHABLE; total];
            let goal_sub: Vec<u32> = g.iter().map(|&a| agents[a].shelter).collect();
            dist[flat(&goal_sub)] = 0;
            let mut frontier = vec![goal_sub];
            let mut depth = 0;
            while !frontier.is_empty() {
                depth += 1;
                let mut next = Vec::new();
                for q in &frontier {
                    for d in 0..4 {
                        // All predecessor tuples: cartesian product of rev lists.
                        let lists: Vec<&Vec<u32>> =
                            g.iter().zip(q).map(|(&a, &qa)| &rev[a][d][qa as usize]).collect();
                        if lists.iter().any(|l| l.is_empty()) {
                            continue;
                        }
                        let mut ctr = vec![0usize; g.len()];
                        loop {
                            let p: Vec<u32> = ctr.iter().zip(&lists).map(|(&c, l)| l[c]).collect();
                            let f = flat(&p);
                            if dist[f] == UNREACHABLE {
                                dist[f] = depth;
                                next.push(p);
                            }
                            let mut i = g.len();
                            loop {
                                if i == 0 {
                                    break;
                                }
                                i -= 1;
                                ctr[i] += 1;
                                if ctr[i] < lists[i].len() {
                                    break;
                                }
                                ctr[i] = 0;
                            }
                            if ctr.iter().all(|&c| c == 0) {
                                break;
                            }
                        }
                    }
                }
                frontier = next;
            }
            dist
        })
        .collect();

    let heuristic = |pos: &[u32]| -> u32 {
        let mut best = 0;
        for (g, t) in groups.iter().zip(&tables) {
            let f = g.iter().fold(0usize, |acc, &a| acc * agents[a].moves.len() + pos[a] as usize);
            best = best.max(t[f]);
            if best == UNREACHABLE {
                break;
            }
        }
        best
    };

    // A* search over joint positions.
    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, HashMap};
    let h0 = heuristic(&start);
    assert_ne!(h0, UNREACHABLE, "goal unreachable in broadcast mode");
    let mut best_g: HashMap<u128, u32> = HashMap::new();
    best_g.insert(encode(&start), 0);
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((h0, 0u32, start)));
    while let Some(Reverse((_, g, pos))) = heap.pop() {
        let key = encode(&pos);
        if key == goal_key {
            return g as u64;
        }
        if best_g.get(&key).map_or(false, |&b| b < g) {
            continue;
        }
        for d in 0..4 {
            let np: Vec<u32> = pos.iter().zip(&agents).map(|(&p, a)| a.moves[p as usize][d]).collect();
            let h = heuristic(&np);
            if h == UNREACHABLE {
                continue;
            }
            let nk = encode(&np);
            let ng = g + 1;
            if best_g.get(&nk).map_or(true, |&b| ng < b) {
                best_g.insert(nk, ng);
                heap.push(Reverse((ng + h, ng, np)));
            }
        }
    }
    panic!("goal unreachable in broadcast mode");
}

fn part2(input: &str) -> u64 {
    regions(input).iter().map(|r| broadcast_min(r)).product()
}

fn main() {
    let ex = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    let rs = regions(ex);
    let per: Vec<u64> = rs.iter().map(|r| min_instructions(r)).collect();
    assert_eq!(per, vec![28, 36, 48]);
    assert_eq!(part1(ex), 48384);
    let per2: Vec<u64> = rs.iter().map(|r| broadcast_min(r)).collect();
    assert_eq!(per2, vec![21, 16, 34]);

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    let per: Vec<u64> = regions(&input).iter().map(|r| min_instructions(r)).collect();
    eprintln!("Per region: {per:?}");
    println!("Part 1: {}", part1(&input));
    for (i, r) in regions(&input).iter().enumerate() {
        let t = std::time::Instant::now();
        let v = broadcast_min(r);
        eprintln!("Region {i}: {v} ({:?})", t.elapsed());
    }
    println!("Part 2: {}", part2(&input));
}
