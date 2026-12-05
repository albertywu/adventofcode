// Day 24: part 1 intersects 2D paths with exact i128 cross products. Part 2: cross-product equations of 3 hailstones are linear in (p, v);
// solve the 6x6 system by Gaussian elimination modulo the prime 2**61-1 (the true solution is a small integer, so it is recovered exactly).
use std::env;
use std::fs;

const M: u128 = (1 << 61) - 1;
type Vec3 = [i128; 3];

fn mulmod(a: u128, b: u128) -> u128 {
    a * b % M
}

fn powmod(mut b: u128, mut e: u128) -> u128 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 {
            r = mulmod(r, b);
        }
        b = mulmod(b, b);
        e >>= 1;
    }
    r
}

fn tomod(x: i128) -> u128 {
    x.rem_euclid(M as i128) as u128
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn parse3(s: &str) -> Vec3 {
    let v: Vec<i128> = s.split(',').map(|x| x.trim().parse().unwrap()).collect();
    [v[0], v[1], v[2]]
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let stones: Vec<(Vec3, Vec3)> = data
        .trim()
        .lines()
        .map(|l| {
            let (p, v) = l.split_once('@').unwrap();
            (parse3(p), parse3(v))
        })
        .collect();
    let (lo, hi) = (200000000000000i128, 400000000000000i128);
    let mut count = 0;
    for i in 0..stones.len() {
        let (p, v) = stones[i];
        for j in i + 1..stones.len() {
            let (q, w) = stones[j];
            let mut den = v[0] * w[1] - v[1] * w[0];
            if den == 0 {
                continue;
            }
            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
            let mut tn = dx * w[1] - dy * w[0];
            let mut sn = dx * v[1] - dy * v[0];
            if den < 0 {
                den = -den;
                tn = -tn;
                sn = -sn;
            }
            if tn < 0 || sn < 0 {
                continue;
            }
            let x = p[0] * den + tn * v[0];
            let y = p[1] * den + tn * v[1];
            if lo * den <= x && x <= hi * den && lo * den <= y && y <= hi * den {
                count += 1;
            }
        }
    }
    println!("{}", count);

    let (p1, v1) = stones[0];
    let mut m = [[0u128; 7]; 6];
    let mut row = 0;
    for &(pa, va) in &stones[1..3] {
        let (dv, dp) = (sub(v1, va), sub(p1, pa));
        let rhs = sub(cross(p1, v1), cross(pa, va));
        let coef = [
            [0, dv[2], -dv[1], 0, -dp[2], dp[1]],
            [-dv[2], 0, dv[0], dp[2], 0, -dp[0]],
            [dv[1], -dv[0], 0, -dp[1], dp[0], 0],
        ];
        for k in 0..3 {
            for c in 0..6 {
                m[row][c] = tomod(coef[k][c]);
            }
            m[row][6] = tomod(rhs[k]);
            row += 1;
        }
    }
    for col in 0..6 {
        let piv = (col..6).find(|&r| m[r][col] != 0).unwrap();
        m.swap(col, piv);
        let inv = powmod(m[col][col], M - 2);
        for c in 0..7 {
            m[col][c] = mulmod(m[col][c], inv);
        }
        for r in 0..6 {
            if r != col && m[r][col] != 0 {
                let f = m[r][col];
                for c in 0..7 {
                    m[r][c] = (m[r][c] + M - mulmod(f, m[col][c])) % M;
                }
            }
        }
    }
    let sum: i128 = (0..3).map(|i| if m[i][6] > M / 2 { m[i][6] as i128 - M as i128 } else { m[i][6] as i128 }).sum();
    println!("{}", sum);
}
