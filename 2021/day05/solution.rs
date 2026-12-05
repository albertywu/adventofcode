// Rasterize each segment onto a grid of counters; count cells covered >= 2 times (axis-aligned only, then with diagonals).
use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let segs: Vec<[i64; 4]> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i64> = l
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            [v[0], v[1], v[2], v[3]]
        })
        .collect();
    let overlaps = |diagonals: bool| -> usize {
        let mut g: HashMap<(i64, i64), u32> = HashMap::new();
        for s in &segs {
            let (dx, dy) = ((s[2] - s[0]).signum(), (s[3] - s[1]).signum());
            if dx != 0 && dy != 0 && !diagonals {
                continue;
            }
            let n = (s[2] - s[0]).abs().max((s[3] - s[1]).abs());
            for i in 0..=n {
                *g.entry((s[0] + i * dx, s[1] + i * dy)).or_insert(0) += 1;
            }
        }
        g.values().filter(|&&v| v >= 2).count()
    };
    println!("{}", overlaps(false));
    println!("{}", overlaps(true));
}
