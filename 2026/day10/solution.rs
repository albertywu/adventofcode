//! Each robot lives in its own walled-off section of the region, with its own shelter.
//! Part 1: robots move independently, so the answer per region is a min-cost assignment of
//! robots to shelters by maze distance (bitmask DP).
//! Part 2: one broadcast moves every robot, so search the joint state (one cell per robot)
//! with A*. The heuristic is the largest exact broadcast distance of any 3 robots (or all
//! of them, if fewer): a reverse BFS over those robots' joint states. It never
//! overestimates, because the full group needs at least as many instructions as any subset.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::env;
use std::fs;

const DIRS: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const SUBSET: usize = 3;

type Pt = (usize, usize);

fn bfs(g: &[&[u8]], s: Pt) -> HashMap<Pt, i64> {
    let mut dist = HashMap::from([(s, 0)]);
    let mut q = VecDeque::from([s]);
    while let Some((r, c)) = q.pop_front() {
        let d0 = dist[&(r, c)];
        for (dr, dc) in DIRS {
            let (nr, nc) = (r as i64 + dr, c as i64 + dc);
            if nr < 0 || nc < 0 || nr as usize >= g.len() || nc as usize >= g[0].len() {
                continue;
            }
            let n = (nr as usize, nc as usize);
            if g[n.0][n.1] != b'#' && !dist.contains_key(&n) {
                dist.insert(n, d0 + 1);
                q.push_back(n);
            }
        }
    }
    dist
}

fn find(g: &[&[u8]], ch: u8) -> Vec<Pt> {
    let mut out = Vec::new();
    for (r, row) in g.iter().enumerate() {
        for (c, &x) in row.iter().enumerate() {
            if x == ch {
                out.push((r, c));
            }
        }
    }
    out
}

/// Fewest single-robot instructions: min-cost robot -> shelter assignment.
fn assignment_cost(g: &[&[u8]]) -> i64 {
    let shelters = find(g, b'S');
    let mut dp: HashMap<usize, i64> = HashMap::from([(0, 0)]);
    for rb in find(g, b'@') {
        let dist = bfs(g, rb);
        let mut nxt: HashMap<usize, i64> = HashMap::new();
        for (&mask, &v) in &dp {
            for (j, s) in shelters.iter().enumerate() {
                if let Some(&dj) = dist.get(s) {
                    if mask >> j & 1 == 0 {
                        let e = nxt.entry(mask | 1 << j).or_insert(i64::MAX);
                        *e = (*e).min(v + dj);
                    }
                }
            }
        }
        dp = nxt;
    }
    *dp.values().min().expect("no assignment")
}

struct Section {
    start: usize,
    shelter: usize,
    size: usize,
    trans: Vec<[usize; 4]>,
}

/// Per robot: its section with cells numbered from 0.
fn sections(g: &[&[u8]]) -> Vec<Section> {
    find(g, b'@')
        .into_iter()
        .map(|rb| {
            let mut cells: Vec<Pt> = bfs(g, rb).into_keys().collect();
            cells.sort();
            let idx: HashMap<Pt, usize> = cells.iter().enumerate().map(|(i, &p)| (p, i)).collect();
            let trans = cells
                .iter()
                .enumerate()
                .map(|(i, &(r, c))| {
                    let mut t = [i; 4];
                    for (d, (dr, dc)) in DIRS.iter().enumerate() {
                        let n = ((r as i64 + dr) as usize, (c as i64 + dc) as usize);
                        if let Some(&j) = idx.get(&n) {
                            t[d] = j;
                        }
                    }
                    t
                })
                .collect();
            let shelters: Vec<usize> = cells.iter().filter(|p| g[p.0][p.1] == b'S').map(|p| idx[p]).collect();
            assert_eq!(shelters.len(), 1, "expected one shelter per robot section");
            Section { start: idx[&rb], shelter: shelters[0], size: cells.len(), trans }
        })
        .collect()
}

fn encode(values: impl Iterator<Item = usize>, sizes: &[usize]) -> u64 {
    values.zip(sizes).fold(0u64, |v, (x, &s)| v * s as u64 + x as u64)
}

fn combinations(n: usize, k: usize) -> Vec<Vec<usize>> {
    fn rec(start: usize, n: usize, k: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if cur.len() == k {
            out.push(cur.clone());
            return;
        }
        for i in start..n {
            cur.push(i);
            rec(i + 1, n, k, cur, out);
            cur.pop();
        }
    }
    let mut out = Vec::new();
    rec(0, n, k, &mut Vec::new(), &mut out);
    out
}

struct Table {
    sub: Vec<usize>,
    sizes: Vec<usize>,
    dist: Vec<i32>,
}

/// Exact broadcast distance to the goal for every joint state of the robots in sub.
fn subset_table(secs: &[Section], sub: Vec<usize>) -> Table {
    let sizes: Vec<usize> = sub.iter().map(|&k| secs[k].size).collect();
    let n: usize = sizes.iter().product();
    let mut preds: Vec<Vec<u32>> = vec![Vec::new(); n];
    let mut state = vec![0usize; sub.len()];
    for v in 0..n {
        let mut rest = v;
        for i in (0..sizes.len()).rev() {
            state[i] = rest % sizes[i];
            rest /= sizes[i];
        }
        for d in 0..4 {
            let to = encode(sub.iter().zip(&state).map(|(&k, &x)| secs[k].trans[x][d]), &sizes) as usize;
            preds[to].push(v as u32);
        }
    }
    let mut dist = vec![-1i32; n];
    let goal = encode(sub.iter().map(|&k| secs[k].shelter), &sizes) as usize;
    dist[goal] = 0;
    let mut q = vec![goal as u32];
    let mut i = 0;
    while i < q.len() {
        let v = q[i] as usize;
        for &u in &preds[v] {
            if dist[u as usize] < 0 {
                dist[u as usize] = dist[v] + 1;
                q.push(u);
            }
        }
        i += 1;
    }
    Table { sub, sizes, dist }
}

/// Fewest broadcast instructions: A* over joint robot positions.
fn broadcast_cost(g: &[&[u8]]) -> i64 {
    let secs = sections(g);
    let k = secs.len();
    let sizes: Vec<usize> = secs.iter().map(|s| s.size).collect();
    assert!(sizes.iter().map(|&s| s as f64).product::<f64>() < 2f64.powi(63), "joint state does not fit in 64 bits");
    let tables: Vec<Table> = combinations(k, SUBSET.min(k)).into_iter().map(|sub| subset_table(&secs, sub)).collect();
    const UNREACHABLE: i64 = 1 << 30;
    let h = |state: &[usize]| -> i64 {
        tables
            .iter()
            .map(|t| {
                let d = t.dist[encode(t.sub.iter().map(|&i| state[i]), &t.sizes) as usize];
                if d < 0 { UNREACHABLE } else { d as i64 }
            })
            .max()
            .unwrap_or(0)
    };
    let start: Vec<usize> = secs.iter().map(|s| s.start).collect();
    let goal_key = encode(secs.iter().map(|s| s.shelter), &sizes);
    let mut best_g: HashMap<u64, i64> = HashMap::from([(encode(start.iter().copied(), &sizes), 0)]);
    let mut pq = BinaryHeap::from([Reverse((h(&start), 0i64, start))]);
    while let Some(Reverse((_, gc, state))) = pq.pop() {
        let key = encode(state.iter().copied(), &sizes);
        if best_g[&key] != gc {
            continue;
        }
        if key == goal_key {
            return gc;
        }
        for d in 0..4 {
            let nxt: Vec<usize> = state.iter().enumerate().map(|(i, &x)| secs[i].trans[x][d]).collect();
            let nk = encode(nxt.iter().copied(), &sizes);
            if gc + 1 < *best_g.get(&nk).unwrap_or(&UNREACHABLE) {
                best_g.insert(nk, gc + 1);
                pq.push(Reverse((gc + 1 + h(&nxt), gc + 1, nxt)));
            }
        }
    }
    panic!("robots can never all be sheltered");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let text = fs::read_to_string(args.get(1).map(String::as_str).unwrap_or("input.txt")).expect("read input");
    let (mut p1, mut p2) = (1i64, 1i64);
    for block in text.trim().split("\n\n") {
        let g: Vec<&[u8]> = block.lines().map(|l| l.as_bytes()).collect();
        p1 *= assignment_cost(&g);
        p2 *= broadcast_cost(&g);
    }
    println!("{}", p1);
    println!("{}", p2);
}
