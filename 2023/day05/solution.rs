// Day 5: push seed intervals through each mapping stage, splitting intervals at mapping-range boundaries.
use std::fs;

type Iv = (i64, i64);

fn solve(mut intervals: Vec<Iv>, maps: &[Vec<[i64; 3]>]) -> i64 {
    for m in maps {
        let mut out: Vec<Iv> = vec![];
        let mut todo = intervals;
        for &[dst, src, n] in m {
            let mut rest = vec![];
            for &(lo, hi) in &todo {
                let (a, b) = (lo.max(src), hi.min(src + n));
                if a < b { out.push((a - src + dst, b - src + dst)); }
                if lo < hi.min(src) { rest.push((lo, hi.min(src))); }
                if lo.max(src + n) < hi { rest.push((lo.max(src + n), hi)); }
            }
            todo = rest;
        }
        out.extend(todo); // uncovered parts map to themselves
        intervals = out;
    }
    intervals.iter().map(|x| x.0).min().unwrap()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let blocks: Vec<&str> = data.trim().split("\n\n").collect();
    let seeds: Vec<i64> = blocks[0].split(':').nth(1).unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
    let maps: Vec<Vec<[i64; 3]>> = blocks[1..].iter().map(|b| {
        b.lines().skip(1).map(|l| {
            let v: Vec<i64> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        }).collect()
    }).collect();
    let s1: Vec<Iv> = seeds.iter().map(|&s| (s, s + 1)).collect();
    let s2: Vec<Iv> = seeds.chunks(2).map(|c| (c[0], c[0] + c[1])).collect();
    println!("{}\n{}", solve(s1, &maps), solve(s2, &maps));
}
