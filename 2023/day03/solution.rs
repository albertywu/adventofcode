// Day 3: scan numbers; a number is a part if any neighbour is a symbol. '*' touching exactly two numbers is a gear.
use std::collections::HashMap;
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let g: Vec<&[u8]> = data.split_whitespace().map(|l| l.as_bytes()).collect();
    let (h, w) = (g.len(), g[0].len());
    let mut p1 = 0u64;
    let mut gears: HashMap<usize, Vec<u64>> = HashMap::new();
    for r in 0..h {
        let mut c = 0;
        while c < w {
            if !g[r][c].is_ascii_digit() { c += 1; continue; }
            let mut e = c;
            while e < w && g[r][e].is_ascii_digit() { e += 1; }
            let n: u64 = std::str::from_utf8(&g[r][c..e]).unwrap().parse().unwrap();
            let mut part = false;
            for rr in r.saturating_sub(1)..(r + 2).min(h) {
                for cc in c.saturating_sub(1)..(e + 1).min(w) {
                    let ch = g[rr][cc];
                    if !ch.is_ascii_digit() && ch != b'.' {
                        part = true;
                        if ch == b'*' { gears.entry(rr * w + cc).or_default().push(n); }
                    }
                }
            }
            if part { p1 += n; }
            c = e;
        }
    }
    let p2: u64 = gears.values().filter(|v| v.len() == 2).map(|v| v[0] * v[1]).sum();
    println!("{}\n{}", p1, p2);
}
