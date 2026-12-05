// Day 18: part 1 counts cube faces not touching another cube; part 2 flood-fills the surrounding air and counts only
// faces touching that outside air.
use std::collections::HashSet;
use std::fs;

type P = (i32, i32, i32);
const DIRS: [P; 6] = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];

fn add(p: P, d: P) -> P {
    (p.0 + d.0, p.1 + d.1, p.2 + d.2)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(path).unwrap();
    let cubes: Vec<P> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i32> = l.split(',').map(|s| s.trim().parse().unwrap()).collect();
            (v[0], v[1], v[2])
        })
        .collect();
    let set: HashSet<P> = cubes.iter().cloned().collect();
    let p1 = cubes.iter().map(|&c| DIRS.iter().filter(|&&d| !set.contains(&add(c, d))).count()).sum::<usize>();
    println!("{}", p1);

    let lo = cubes.iter().map(|c| c.0.min(c.1).min(c.2)).min().unwrap() - 1;
    let hi = cubes.iter().map(|c| c.0.max(c.1).max(c.2)).max().unwrap() + 1;
    let start = (lo, lo, lo);
    let mut air: HashSet<P> = HashSet::new();
    air.insert(start);
    let mut q = vec![start];
    let mut h = 0;
    while h < q.len() {
        let p = q[h];
        h += 1;
        for d in DIRS {
            let n = add(p, d);
            let inside = [n.0, n.1, n.2].iter().all(|&v| v >= lo && v <= hi);
            if inside && !set.contains(&n) && air.insert(n) {
                q.push(n);
            }
        }
    }
    let p2 = cubes.iter().map(|&c| DIRS.iter().filter(|&&d| air.contains(&add(c, d))).count()).sum::<usize>();
    println!("{}", p2);
}
