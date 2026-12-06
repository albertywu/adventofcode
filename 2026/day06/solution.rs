use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;

type Adj = HashMap<i64, HashSet<i64>>;

// The 8 rotations/flips of the grid as (row, col) -> (x, y) linear maps.
const ORIENTS: [[i64; 4]; 8] = [
    [1, 0, 0, 1], [0, 1, 1, 0], [-1, 0, 0, 1], [0, -1, 1, 0],
    [1, 0, 0, -1], [0, 1, -1, 0], [-1, 0, 0, -1], [0, -1, -1, 0],
];

fn parse(path: &str) -> Adj {
    let text = fs::read_to_string(path).expect("read input");
    let mut adj: Adj = HashMap::new();
    for line in text.split_whitespace() {
        let (a, rest) = line.split_once('-').unwrap();
        let a: i64 = a.parse().unwrap();
        for b in rest.split(',') {
            let b: i64 = b.parse().unwrap();
            adj.entry(a).or_default().insert(b);
            adj.entry(b).or_default().insert(a);
        }
    }
    adj
}

fn bfs(adj: &Adj, s: i64) -> HashMap<i64, i64> {
    let mut d = HashMap::from([(s, 0)]);
    let mut q = VecDeque::from([s]);
    while let Some(u) = q.pop_front() {
        let du = d[&u];
        for &v in &adj[&u] {
            if !d.contains_key(&v) {
                d.insert(v, du + 1);
                q.push_back(v);
            }
        }
    }
    d
}

/// Map each light to (row, col) by distances from two corners on one side.
fn layout(adj: &Adj) -> (i64, HashMap<i64, (i64, i64)>) {
    let n = (adj.len() as f64).sqrt().round() as i64;
    let mut corners: Vec<i64> = adj.iter().filter(|(_, v)| v.len() == 2).map(|(&k, _)| k).collect();
    corners.sort();
    let d0 = bfs(adj, corners[0]);
    let c1 = *corners.iter().find(|c| d0[c] == n - 1).unwrap();
    let d1 = bfs(adj, c1);
    let pos = adj
        .keys()
        .map(|&k| {
            let r = (d0[&k] + d1[&k] - (n - 1)) / 2;
            (k, (r, d0[&k] - r))
        })
        .collect();
    (n, pos)
}

fn place(pos: &HashMap<i64, (i64, i64)>, anchors: &[(i64, i64, i64)], target: i64) -> String {
    for o in ORIENTS {
        let f = |p: (i64, i64)| (o[0] * p.0 + o[1] * p.1, o[2] * p.0 + o[3] * p.1);
        let (i0, x0, y0) = anchors[0];
        let (fx, fy) = f(pos[&i0]);
        let (tx, ty) = (x0 - fx, y0 - fy);
        if anchors.iter().all(|&(i, x, y)| {
            let (px, py) = f(pos[&i]);
            px + tx == x && py + ty == y
        }) {
            let (x, y) = f(pos[&target]);
            return format!("{},{}", x + tx, y + ty);
        }
    }
    panic!("no orientation fits the anchors");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = args.get(1).map(String::as_str).unwrap_or("input.txt");
    // Part 2 anchors (light ID -> x,y) and the light to locate; argv overrides them.
    let mut anchors = vec![(1, 47, 30), (2, 29, 59), (3, 56, 35)];
    let mut target = 2026;
    if args.len() >= 6 {
        for i in 0..3 {
            let (x, y) = args[2 + i].split_once(',').unwrap();
            anchors[i] = (i as i64 + 1, x.parse().unwrap(), y.parse().unwrap());
        }
        target = args[5].parse().unwrap();
    }
    let adj = parse(path);
    let (n, pos) = layout(&adj);
    let h = (n - 1) / 2;
    for (k, &p) in &pos {
        if p == (h, h) {
            println!("{}", k);
        }
    }
    println!("{}", place(&pos, &anchors, target));
}
