// Day 15: part 1 merges per-sensor intervals on one row; part 2 intersects the diagonals just outside each sensor's
// diamond (the lone gap must lie on such a crossing) and tests candidates against every sensor.
use std::collections::BTreeSet;
use std::fs;

fn nums(s: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let neg = i > 0 && b[i - 1] == b'-';
            let mut n = 0i64;
            while i < b.len() && b[i].is_ascii_digit() {
                n = n * 10 + (b[i] - b'0') as i64;
                i += 1;
            }
            out.push(if neg { -n } else { n });
        } else {
            i += 1;
        }
    }
    out
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(p).unwrap();
    let mut s: Vec<(i64, i64, i64, i64, i64)> = Vec::new();
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        let v = nums(l);
        s.push((v[0], v[1], v[2], v[3], (v[0] - v[2]).abs() + (v[1] - v[3]).abs()));
    }
    let big = s.iter().map(|t| t.0.abs().max(t.1.abs()).max(t.2.abs()).max(t.3.abs())).max().unwrap();
    let (row, lim) = if big <= 100 { (10, 20) } else { (2000000, 4000000) };

    let mut iv: Vec<(i64, i64)> = Vec::new();
    for &(sx, sy, _, _, r) in &s {
        let w = r - (sy - row).abs();
        if w >= 0 {
            iv.push((sx - w, sx + w));
        }
    }
    iv.sort();
    let mut covered = 0;
    let mut hi: Option<i64> = None;
    for (a, b) in iv {
        match hi {
            Some(h) if a <= h => {
                if b > h {
                    covered += b - h;
                    hi = Some(b);
                }
            }
            _ => {
                covered += b - a + 1;
                hi = Some(b);
            }
        }
    }
    let beacons: BTreeSet<i64> = s.iter().filter(|t| t.3 == row).map(|t| t.2).collect();
    println!("{}", covered - beacons.len() as i64);

    let mut asc = BTreeSet::new();
    let mut desc = BTreeSet::new();
    for &(sx, sy, _, _, r) in &s {
        for d in [r + 1, -r - 1] {
            asc.insert(sy - sx + d);
            desc.insert(sy + sx + d);
        }
    }
    for &a in &asc {
        for &b in &desc {
            if (a + b) % 2 != 0 {
                continue;
            }
            let (x, y) = ((b - a) / 2, (a + b) / 2);
            if x < 0 || x > lim || y < 0 || y > lim {
                continue;
            }
            if s.iter().all(|&(sx, sy, _, _, r)| (x - sx).abs() + (y - sy).abs() > r) {
                println!("{}", x * 4000000 + y);
                return;
            }
        }
    }
}
