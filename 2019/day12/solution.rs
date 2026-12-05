// N-body: simulate 1000 steps for energy; axes are independent, so part 2 = LCM of per-axis cycle lengths.
use std::fs;

fn step(p: &mut [i64], v: &mut [i64]) {
    let n = p.len();
    for i in 0..n {
        for j in 0..n {
            v[i] += (p[j] - p[i]).signum();
        }
    }
    for i in 0..n {
        p[i] += v[i];
    }
}

fn period(a: &[i64]) -> u64 {
    let mut p = a.to_vec();
    let mut v = vec![0i64; a.len()];
    let mut n = 0u64;
    loop {
        step(&mut p, &mut v);
        n += 1;
        if p == a && v.iter().all(|&x| x == 0) {
            return n;
        }
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut axes: Vec<Vec<i64>> = vec![Vec::new(); 3];
    for line in text.lines() {
        let nums: Vec<i64> = line
            .split(|c: char| !(c.is_ascii_digit() || c == '-'))
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        if nums.len() < 3 {
            continue;
        }
        for a in 0..3 {
            axes[a].push(nums[a]);
        }
    }
    let mut ps = axes.clone();
    let mut vs: Vec<Vec<i64>> = axes.iter().map(|a| vec![0; a.len()]).collect();
    for _ in 0..1000 {
        for a in 0..3 {
            step(&mut ps[a], &mut vs[a]);
        }
    }
    let mut total = 0i64;
    for i in 0..ps[0].len() {
        let pot: i64 = (0..3).map(|a| ps[a][i].abs()).sum();
        let kin: i64 = (0..3).map(|a| vs[a][i].abs()).sum();
        total += pot * kin;
    }
    println!("{}", total);
    let mut l = 1u64;
    for a in &axes {
        let t = period(a);
        l = l / gcd(l, t) * t;
    }
    println!("{}", l);
}
