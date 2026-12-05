// Part 1: count viable pairs. Part 2: BFS over (empty node, goal data) positions; huge nodes act as walls.
use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    // (x, y) -> (size, used, avail)
    let mut nodes: HashMap<(i32, i32), (i32, i32, i32)> = HashMap::new();
    for l in data.lines() {
        let Some(rest) = l.strip_prefix("/dev/grid/node-x") else { continue };
        let f: Vec<&str> = rest.split(|c: char| c == '-' || c.is_whitespace()).filter(|s| !s.is_empty()).collect();
        let num = |s: &str| s.trim_start_matches('y').trim_end_matches('T').parse::<i32>().unwrap();
        nodes.insert((num(f[0]), num(f[1])), (num(f[2]), num(f[3]), num(f[4])));
    }
    let mut pairs = 0;
    for (pa, a) in &nodes {
        for (pb, b) in &nodes {
            if pa != pb && a.1 > 0 && a.1 <= b.2 {
                pairs += 1;
            }
        }
    }
    println!("{}", pairs);

    let (&empty, &(esize, _, _)) = nodes.iter().find(|(_, v)| v.1 == 0).unwrap();
    let w = nodes.keys().map(|k| k.0).max().unwrap();
    let start = (empty, (w, 0));
    let mut seen = HashSet::from([start]);
    let mut q = VecDeque::from([(start, 0)]);
    while let Some(((e, g), d)) = q.pop_front() {
        if g == (0, 0) {
            println!("{}", d);
            return;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (e.0 + dx, e.1 + dy);
            match nodes.get(&n) {
                Some(v) if v.1 <= esize => {}
                _ => continue,
            }
            let s = (n, if n == g { e } else { g });
            if seen.insert(s) {
                q.push_back((s, d + 1));
            }
        }
    }
}
