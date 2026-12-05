// Sort all pairs by distance, union-find: p1 = product of 3 largest circles after K links (K=10 for the 20-box example, else 1000);
// p2 = product of X coords of the pair whose link merges everything into one circuit.
use std::env;
use std::fs;

fn find(parent: &mut Vec<usize>, mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let pts: Vec<[i64; 3]> = data
        .split_whitespace()
        .map(|l| {
            let v: Vec<i64> = l.split(',').map(|x| x.parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect();
    let n = pts.len();
    let k = if n == 20 { 10 } else { 1000 };
    let mut pairs: Vec<(i64, usize, usize)> = vec![];
    for i in 0..n {
        for j in i + 1..n {
            let d: i64 = (0..3).map(|c| (pts[i][c] - pts[j][c]).pow(2)).sum();
            pairs.push((d, i, j));
        }
    }
    pairs.sort();
    let mut parent: Vec<usize> = (0..n).collect();
    let mut size = vec![1usize; n];
    let mut comps = n;
    let (mut p1, mut p2): (Option<usize>, Option<i64>) = (None, None);
    for (idx, &(_, i, j)) in pairs.iter().enumerate() {
        let (mut a, mut b) = (find(&mut parent, i), find(&mut parent, j));
        if a != b {
            if size[a] < size[b] {
                std::mem::swap(&mut a, &mut b);
            }
            parent[b] = a;
            size[a] += size[b];
            comps -= 1;
            if comps == 1 {
                p2 = Some(pts[i][0] * pts[j][0]);
            }
        }
        if idx + 1 == k {
            let mut top: Vec<usize> = (0..n).filter(|&r| find(&mut parent, r) == r).map(|r| size[r]).collect();
            top.sort_by(|a, b| b.cmp(a));
            p1 = Some(top[0] * top[1] * top[2]);
        }
        if p1.is_some() && p2.is_some() {
            break;
        }
    }
    println!("{}", p1.unwrap());
    println!("{}", p2.unwrap());
}
