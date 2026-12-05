// Enumerate all equipment loadouts; min cost that wins (part 1), max cost that loses (part 2).
use std::env;
use std::fs;

fn ceil(a: i32, b: i32) -> i32 {
    (a + b - 1) / b
}

fn main() {
    let p = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(p).unwrap();
    let v: Vec<i32> = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    let (bh, bd, ba) = (v[0], v[1], v[2]);
    let w = [[8, 4, 0], [10, 5, 0], [25, 6, 0], [40, 7, 0], [74, 8, 0]];
    let a = [[0, 0, 0], [13, 0, 1], [31, 0, 2], [53, 0, 3], [75, 0, 4], [102, 0, 5]];
    let r = [[25, 1, 0], [50, 2, 0], [100, 3, 0], [20, 0, 1], [40, 0, 2], [80, 0, 3]];
    let (mut best, mut worst) = (i32::MAX, 0);
    for wi in &w {
        for ai in &a {
            for m in 0u32..64 {
                if m.count_ones() > 2 {
                    continue;
                }
                let mut t = [wi[0] + ai[0], wi[1] + ai[1], wi[2] + ai[2]];
                for i in 0..6 {
                    if m >> i & 1 == 1 {
                        for k in 0..3 {
                            t[k] += r[i][k];
                        }
                    }
                }
                let pt = ceil(bh, 1.max(t[1] - ba));
                let bt = ceil(100, 1.max(bd - t[2]));
                if pt <= bt {
                    best = best.min(t[0]);
                } else {
                    worst = worst.max(t[0]);
                }
            }
        }
    }
    println!("{}\n{}", best, worst);
}
