// Day 16: Floyd-Warshall distances, then DFS over useful valves recording the best pressure per opened-set bitmask;
// part 2 is the best sum over two disjoint masks (me and the elephant).
use std::fs;

struct Ctx {
    d: Vec<Vec<i64>>,
    flow: Vec<i64>,
    useful: Vec<usize>,
    best: Vec<i64>,
}

fn dfs(c: &mut Ctx, pos: usize, left: i64, mask: usize, pressure: i64) {
    if c.best[mask] < pressure {
        c.best[mask] = pressure;
    }
    for bi in 0..c.useful.len() {
        let v = c.useful[bi];
        let t = left - c.d[pos][v] - 1;
        if mask & (1 << bi) == 0 && t > 0 {
            let p = pressure + t * c.flow[v];
            dfs(c, v, t, mask | (1 << bi), p);
        }
    }
}

fn best_per_mask(c: &mut Ctx, minutes: i64, start: usize) -> Vec<i64> {
    c.best = vec![-1; 1 << c.useful.len()];
    dfs(c, start, minutes, 0, 0);
    c.best.clone()
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(p).unwrap();
    let mut names: Vec<String> = Vec::new();
    let mut flow = Vec::new();
    let mut adj: Vec<Vec<String>> = Vec::new();
    for l in text.lines().filter(|l| l.starts_with("Valve")) {
        let (left, right) = l.split_once(';').unwrap();
        let w: Vec<&str> = left.split_whitespace().collect();
        names.push(w[1].to_string());
        flow.push(w[4][5..].parse::<i64>().unwrap());
        let tail = right.trim_start().splitn(5, ' ').nth(4).unwrap();
        adj.push(tail.trim().split(", ").map(|s| s.to_string()).collect());
    }
    let n = names.len();
    let idx = |s: &str| names.iter().position(|x| x == s).unwrap();
    const INF: i64 = 1_000_000_000;
    let mut d = vec![vec![INF; n]; n];
    for i in 0..n {
        d[i][i] = 0;
        for x in &adj[i] {
            d[i][idx(x)] = 1;
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                d[i][j] = d[i][j].min(d[i][k] + d[k][j]);
            }
        }
    }
    let useful: Vec<usize> = (0..n).filter(|&i| flow[i] > 0).collect();
    let start = idx("AA");
    let mut c = Ctx { d, flow, useful, best: vec![] };
    println!("{}", best_per_mask(&mut c, 30, start).into_iter().max().unwrap());
    let mut b: Vec<(usize, i64)> = best_per_mask(&mut c, 26, start)
        .into_iter()
        .enumerate()
        .filter(|&(_, p)| p >= 0)
        .collect();
    b.sort_by(|x, y| y.1.cmp(&x.1));
    let mut ans = 0;
    for i in 0..b.len() {
        if b[i].1 * 2 < ans {
            break;
        }
        for j in i + 1..b.len() {
            if b[i].1 + b[j].1 <= ans {
                break;
            }
            if b[i].0 & b[j].0 == 0 {
                ans = b[i].1 + b[j].1;
            }
        }
    }
    println!("{}", ans);
}
