// Part 1: max rectangle over all red pairs. Part 2: compress coordinates (breakpoints at v and v+1, so every
// cell is uniformly green or not), classify each cell by its corner tile (on the loop, or inside by ray casting),
// prefix-sum the non-green cells; a rectangle is valid iff it covers zero of them.
use std::collections::HashMap;
use std::fs;

fn uniq(mut v: Vec<i64>) -> (Vec<i64>, HashMap<i64, usize>) {
    v.sort();
    v.dedup();
    let idx = v.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    (v, idx)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let data = fs::read_to_string(path).expect("read input");
    let pts: Vec<(i64, i64)> = data
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut f = l.trim().split(',').map(|s| s.parse::<i64>().unwrap());
            (f.next().unwrap(), f.next().unwrap())
        })
        .collect();
    let n = pts.len();
    let (xs, xi) = uniq(pts.iter().flat_map(|p| [p.0, p.0 + 1]).collect());
    let (ys, yi) = uniq(pts.iter().flat_map(|p| [p.1, p.1 + 1]).collect());
    let (w, h) = (xs.len() - 1, ys.len() - 1);

    let mut green = vec![vec![false; w]; h];
    let mut vert: Vec<(i64, i64, i64)> = Vec::new();
    for k in 0..n {
        let (ax, ay) = pts[k];
        let (bx, by) = pts[(k + 1) % n];
        let (x0, x1) = (ax.min(bx), ax.max(bx));
        let (y0, y1) = (ay.min(by), ay.max(by));
        if ax == bx {
            vert.push((ax, y0, y1));
        }
        for cy in yi[&y0]..yi[&(y1 + 1)] {
            for cx in xi[&x0]..xi[&(x1 + 1)] {
                green[cy][cx] = true;
            }
        }
    }
    for cy in 0..h {
        let y = ys[cy];
        let mut cross: Vec<i64> = vert.iter().filter(|e| e.1 <= y && y < e.2).map(|e| e.0).collect();
        cross.sort();
        let (mut k, mut inside) = (0, false);
        for cx in 0..w {
            while k < cross.len() && cross[k] < xs[cx] {
                inside = !inside;
                k += 1;
            }
            if inside {
                green[cy][cx] = true;
            }
        }
    }

    let mut pre = vec![vec![0i32; w + 1]; h + 1];
    for y in 0..h {
        for x in 0..w {
            pre[y + 1][x + 1] = pre[y][x + 1] + pre[y + 1][x] - pre[y][x] + if green[y][x] { 0 } else { 1 };
        }
    }
    let bad = |x0: i64, x1: i64, y0: i64, y1: i64| -> i32 {
        let (a, b, c, d) = (xi[&x0], xi[&(x1 + 1)], yi[&y0], yi[&(y1 + 1)]);
        pre[d][b] - pre[c][b] - pre[d][a] + pre[c][a]
    };

    let (mut p1, mut p2) = (0i64, 0i64);
    for i in 0..n {
        for j in i + 1..n {
            let (x0, x1) = (pts[i].0.min(pts[j].0), pts[i].0.max(pts[j].0));
            let (y0, y1) = (pts[i].1.min(pts[j].1), pts[i].1.max(pts[j].1));
            let a = (x1 - x0 + 1) * (y1 - y0 + 1);
            p1 = p1.max(a);
            if a > p2 && bad(x0, x1, y0, y1) == 0 {
                p2 = a;
            }
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
