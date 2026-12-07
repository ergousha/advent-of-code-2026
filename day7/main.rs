use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone)]
enum Rule {
    At(String, i64, i64),
    From(String, i64, i64, String),
    Between(String, String, String),
}

fn parse_coords(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').expect("missing comma in coords");
    (x.parse().expect("invalid x"), y.parse().expect("invalid y"))
}

fn parse_rules(input: &str) -> Vec<Rule> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                [name, "is", "at", coords] => {
                    let (x, y) = parse_coords(coords);
                    Rule::At((*name).to_string(), x, y)
                }
                [name, "is", delta, "from", base] => {
                    let (dx, dy) = parse_coords(delta);
                    Rule::From((*name).to_string(), dx, dy, (*base).to_string())
                }
                [name, "is", "between", a, "and", b] => {
                    Rule::Between((*name).to_string(), (*a).to_string(), (*b).to_string())
                }
                _ => panic!("unrecognized rule: {line:?}"),
            }
        })
        .collect()
}

/// Solves the linear system defined by `rules` via Gauss-Jordan elimination (RREF)
/// and returns every variable whose coordinates are uniquely determined, verified
/// as exact integers against all fully-determined rules.
fn solve_linear_system(rules: &[Rule]) -> HashMap<String, (f64, f64)> {
    let mut name_to_id: HashMap<String, usize> = HashMap::new();
    let mut id_to_name: Vec<String> = Vec::new();
    let mut intern = |s: &str| -> usize {
        if let Some(&id) = name_to_id.get(s) {
            id
        } else {
            let id = id_to_name.len();
            name_to_id.insert(s.to_string(), id);
            id_to_name.push(s.to_string());
            id
        }
    };

    for r in rules {
        match r {
            Rule::At(a, _, _) => {
                intern(a);
            }
            Rule::From(y, _, _, x) => {
                intern(y);
                intern(x);
            }
            Rule::Between(z, a, b) => {
                intern(z);
                intern(a);
                intern(b);
            }
        }
    }

    let n_vars = id_to_name.len();
    let n_rows = rules.len();
    // Augmented matrix: columns 0..n_vars are coefficients, n_vars is rhs_x, n_vars+1 is rhs_y.
    let stride = n_vars + 2;
    let mut mat = vec![vec![0.0f64; stride]; n_rows];

    for (row_idx, r) in rules.iter().enumerate() {
        let row = &mut mat[row_idx];
        match r {
            Rule::At(a, x, y) => {
                row[name_to_id[a]] = 1.0;
                row[n_vars] = *x as f64;
                row[n_vars + 1] = *y as f64;
            }
            Rule::From(y, dx, dy, x) => {
                row[name_to_id[y]] += 1.0;
                row[name_to_id[x]] -= 1.0;
                row[n_vars] = *dx as f64;
                row[n_vars + 1] = *dy as f64;
            }
            Rule::Between(z, a, b) => {
                row[name_to_id[z]] += 2.0;
                row[name_to_id[a]] -= 1.0;
                row[name_to_id[b]] -= 1.0;
            }
        }
    }

    // Gauss-Jordan elimination to RREF with partial pivoting.
    const EPS: f64 = 1e-9;
    let mut pivot_row = 0usize;
    let mut pivot_cols: Vec<(usize, usize)> = Vec::new(); // (row, col)

    for col in 0..n_vars {
        if pivot_row >= n_rows {
            break;
        }
        let mut best_r = pivot_row;
        let mut best_val = mat[pivot_row][col].abs();
        for r in (pivot_row + 1)..n_rows {
            let v = mat[r][col].abs();
            if v > best_val {
                best_val = v;
                best_r = r;
            }
        }
        if best_val < EPS {
            continue;
        }
        mat.swap(pivot_row, best_r);

        let diag = mat[pivot_row][col];
        for c in col..stride {
            mat[pivot_row][c] /= diag;
        }

        for r in 0..n_rows {
            if r == pivot_row {
                continue;
            }
            let factor = mat[r][col];
            if factor.abs() < EPS {
                continue;
            }
            // Split borrow avoided by cloning pivot row slice from `col..stride`.
            for c in col..stride {
                let pv = mat[pivot_row][c];
                mat[r][c] -= factor * pv;
            }
        }

        pivot_cols.push((pivot_row, col));
        pivot_row += 1;
    }

    // Check consistency on any zero-coefficient rows.
    for r in pivot_row..n_rows {
        assert!(mat[r][n_vars].abs() < 1e-6, "inconsistent x system at row {r}");
        assert!(mat[r][n_vars + 1].abs() < 1e-6, "inconsistent y system at row {r}");
    }

    // Extract variables whose pivot row has no nonzero entries in any other variable column.
    let mut resolved: HashMap<String, (f64, f64)> = HashMap::new();
    for (r, col) in pivot_cols {
        let mut unique = true;
        for c in 0..n_vars {
            if c != col && mat[r][c].abs() > 1e-7 {
                unique = false;
                break;
            }
        }
        if unique {
            resolved.insert(id_to_name[col].clone(), (mat[r][n_vars], mat[r][n_vars + 1]));
        }
    }

    // Verify satisfaction for every rule whose variables are all resolved.
    for r in rules {
        match r {
            Rule::At(a, x, y) => {
                let (rx, ry) = resolved[a];
                assert!((rx - *x as f64).abs() < 1e-6 && (ry - *y as f64).abs() < 1e-6);
            }
            Rule::From(y, dx, dy, x) => {
                if let (Some(&(yx, yy)), Some(&(xx, xy))) = (resolved.get(y), resolved.get(x)) {
                    assert!(
                        (yx - (xx + *dx as f64)).abs() < 1e-6 && (yy - (xy + *dy as f64)).abs() < 1e-6,
                        "check failed for From({y}, {x})"
                    );
                }
            }
            Rule::Between(z, a, b) => {
                if let (Some(&(zx, zy)), Some(&(ax, ay)), Some(&(bx, by))) =
                    (resolved.get(z), resolved.get(a), resolved.get(b))
                {
                    assert!(
                        (2.0 * zx - (ax + bx)).abs() < 1e-6 && (2.0 * zy - (ay + by)).abs() < 1e-6,
                        "check failed for Between({z}, {a}, {b})"
                    );
                }
            }
        }
    }

    resolved
}

fn exact_int_coords(resolved: &HashMap<String, (f64, f64)>, name: &str) -> (i64, i64) {
    let (xf, yf) = *resolved
        .get(name)
        .unwrap_or_else(|| panic!("{name} is not uniquely determined"));
    let xi = xf.round() as i64;
    let yi = yf.round() as i64;
    assert!(
        (xf - xi as f64).abs() < 1e-6 && (yf - yi as f64).abs() < 1e-6,
        "non-integer coords for {name}: ({xf}, {yf})"
    );
    (xi, yi)
}

fn main() {
    let example = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    let ex_resolved = solve_linear_system(&parse_rules(example));
    assert_eq!(exact_int_coords(&ex_resolved, "SHOVEL"), (10185, 13797));

    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    let rules = parse_rules(&input);
    let resolved = solve_linear_system(&rules);
    eprintln!("Uniquely resolved {} variables across {} rules", resolved.len(), rules.len());

    let (sx, sy) = exact_int_coords(&resolved, "SHOVEL");
    println!("Part 1: {sx},{sy}");
    let (xx, xy) = exact_int_coords(&resolved, "X");
    println!("Part 2: {xx},{xy}");
}
