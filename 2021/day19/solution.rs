// Align scanners to scanner 0: for each of the 24 rotations, vote on translation offsets; >= 12 votes = match.
use std::collections::{HashMap, HashSet};

type P = [i32; 3];
type Rot = ([usize; 3], [i32; 3]);

fn rotations() -> Vec<Rot> {
    let perms: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let mut out = Vec::new();
    for perm in perms {
        let mut parity = 0;
        for i in 0..3 {
            for j in i + 1..3 {
                if perm[i] > perm[j] {
                    parity += 1;
                }
            }
        }
        for m in 0..8 {
            let sign = [0, 1, 2].map(|b| if (m >> b) & 1 == 1 { -1 } else { 1 });
            let neg = sign.iter().filter(|&&s| s < 0).count();
            if (parity + neg) % 2 == 0 {
                out.push((perm, sign));
            }
        }
    }
    out
}

fn apply(r: &Rot, p: &P) -> P {
    [0, 1, 2].map(|i| r.1[i] * p[r.0[i]])
}

fn align(rots: &[Rot], known: &[P], beacons: &[P]) -> Option<(P, Vec<P>)> {
    for r in rots {
        let rotated: Vec<P> = beacons.iter().map(|p| apply(r, p)).collect();
        let mut votes: HashMap<P, u32> = HashMap::new();
        for k in known {
            for p in &rotated {
                let off = [k[0] - p[0], k[1] - p[1], k[2] - p[2]];
                let n = votes.entry(off).or_default();
                *n += 1;
                if *n >= 12 {
                    let world = rotated.iter().map(|q| [q[0] + off[0], q[1] + off[1], q[2] + off[2]]).collect();
                    return Some((off, world));
                }
            }
        }
    }
    None
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let mut scanners: Vec<Vec<P>> = data
        .trim()
        .split("\n\n")
        .map(|b| {
            b.lines()
                .skip(1)
                .map(|l| {
                    let v: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect();
                    [v[0], v[1], v[2]]
                })
                .collect()
        })
        .collect();
    let rots = rotations();
    let mut placed: HashMap<usize, P> = HashMap::new();
    placed.insert(0, [0, 0, 0]);
    let mut beacons: HashSet<P> = scanners[0].iter().cloned().collect();
    let mut pending = vec![0usize];
    while let Some(base) = pending.pop() {
        for i in 0..scanners.len() {
            if placed.contains_key(&i) {
                continue;
            }
            if let Some((off, world)) = align(&rots, &scanners[base], &scanners[i]) {
                placed.insert(i, off);
                beacons.extend(world.iter().cloned());
                scanners[i] = world;
                pending.push(i);
            }
        }
    }
    println!("{}", beacons.len());
    let pos: Vec<&P> = placed.values().collect();
    let mut best = 0;
    for p in &pos {
        for q in &pos {
            best = best.max((0..3).map(|i| (p[i] - q[i]).abs()).sum::<i32>());
        }
    }
    println!("{}", best);
}
