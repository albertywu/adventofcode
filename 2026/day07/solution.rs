//! Every instruction is a linear equation (per axis) between location coordinates:
//!   X is at a,b -> X = a;  Y is +dx,+dy from X -> Y - X = dx;  Z is between X and Y -> 2Z - X - Y = 0.
//! Names can be described more than once, so the system is solved jointly: sparse
//! Gauss-Jordan elimination modulo a prime. A location is known when its pivot row has
//! no free variables left; answers are small integers, mapped back as signed values.
use std::collections::HashMap;
use std::env;
use std::fs;

const P: i64 = 2147483647; // 2^31 - 1

fn md(a: i64) -> i64 {
    a.rem_euclid(P)
}

fn inverse(mut a: i64) -> i64 {
    let (mut r, mut e) = (1i64, P - 2);
    while e > 0 {
        if e & 1 == 1 {
            r = r * a % P;
        }
        a = a * a % P;
        e >>= 1;
    }
    r
}

type Row = HashMap<usize, i64>;

fn parse(path: &str) -> (HashMap<String, usize>, Vec<(Row, [i64; 2])>) {
    let text = fs::read_to_string(path).expect("read input");
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut id = |n: &str| {
        let len = ids.len();
        *ids.entry(n.to_string()).or_insert(len)
    };
    let num = |s: &str| s.trim_start_matches('+').parse::<i64>().unwrap();
    let mut eqs = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let w: Vec<&str> = line.split_whitespace().collect();
        // "N is at x,y" | "N is dx,dy from M" | "N is between A and B"
        if w[2] == "at" {
            let (x, y) = w[3].split_once(',').unwrap();
            eqs.push((Row::from([(id(w[0]), 1)]), [num(x), num(y)]));
        } else if w.len() == 5 && w[3] == "from" {
            let (x, y) = w[2].split_once(',').unwrap();
            let (a, b) = (id(w[0]), id(w[4]));
            eqs.push((Row::from([(a, 1), (b, -1)]), [num(x), num(y)]));
        } else if w[2] == "between" {
            let mut row = Row::from([(id(w[0]), 2)]);
            for n in [w[3], w[5]] {
                *row.entry(id(n)).or_insert(0) -= 1;
            }
            row.retain(|_, v| *v != 0);
            eqs.push((row, [0, 0]));
        } else {
            panic!("bad line: {}", line);
        }
    }
    (ids, eqs)
}

/// row -= c * other, mod P.
fn sub_scaled(row: &mut Row, c: i64, other: &Row) {
    for (&k, &b) in other {
        let nv = md(row.get(&k).copied().unwrap_or(0) - c * b % P);
        if nv != 0 {
            row.insert(k, nv);
        } else {
            row.remove(&k);
        }
    }
}

/// Known coordinates on one axis: var id -> value.
fn solve(eqs: &[(Row, [i64; 2])], axis: usize) -> HashMap<usize, i64> {
    let mut piv: HashMap<usize, (Row, i64)> = HashMap::new(); // pivot -> (row without pivot, rhs)
    for (coefs, rhs) in eqs {
        let mut row: Row = coefs.iter().map(|(&k, &v)| (k, md(v))).collect();
        let mut r = md(rhs[axis]);
        let hit: Vec<usize> = row.keys().copied().filter(|v| piv.contains_key(v)).collect();
        for v in hit {
            let c = row.remove(&v).unwrap();
            let (prow, prhs) = &piv[&v];
            sub_scaled(&mut row, c, prow);
            r = md(r - c * prhs % P);
        }
        if row.is_empty() {
            continue; // redundant (consistent) equation
        }
        let p = *row.keys().min().unwrap();
        let inv = inverse(row.remove(&p).unwrap());
        for v in row.values_mut() {
            *v = *v * inv % P;
        }
        r = r * inv % P;
        for (prow, prhs) in piv.values_mut() {
            if let Some(c) = prow.remove(&p) {
                sub_scaled(prow, c, &row);
                *prhs = md(*prhs - c * r % P);
            }
        }
        piv.insert(p, (row, r));
    }
    piv.into_iter()
        .filter(|(_, (row, _))| row.is_empty())
        .map(|(v, (_, r))| (v, if r > P / 2 { r - P } else { r }))
        .collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let (ids, eqs) = parse(args.get(1).map(String::as_str).unwrap_or("input.txt"));
    let (xs, ys) = (solve(&eqs, 0), solve(&eqs, 1));
    let place = |n: &str| match ids.get(n).and_then(|v| Some((xs.get(v)?, ys.get(v)?))) {
        Some((x, y)) => format!("{},{}", x, y),
        None => "unknown".to_string(),
    };
    println!("{}", place("SHOVEL"));
    println!("{}", place("X"));
}
