// Day 12: count arrangements per row with a memoized DP over (position, group index).
// Part 2 unfolds each row five times (joined by '?').
use std::fs;

fn f(s: &[u8], groups: &[usize], i: usize, j: usize, memo: &mut Vec<Vec<i64>>) -> i64 {
    let (n, m) = (s.len(), groups.len());
    if i >= n {
        return if j == m { 1 } else { 0 };
    }
    if memo[i][j] >= 0 {
        return memo[i][j];
    }
    let mut res = 0;
    if s[i] != b'#' {
        res += f(s, groups, i + 1, j, memo);
    }
    if s[i] != b'.' && j < m {
        let g = groups[j];
        if i + g <= n && !s[i..i + g].contains(&b'.') && (i + g == n || s[i + g] != b'#') {
            res += f(s, groups, i + g + 1, j + 1, memo);
        }
    }
    memo[i][j] = res;
    res
}

fn count(s: &str, groups: &[usize]) -> i64 {
    let mut memo = vec![vec![-1i64; groups.len() + 1]; s.len() + 1];
    f(s.as_bytes(), groups, 0, 0, &mut memo)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let mut it = line.split_whitespace();
        let s = it.next().unwrap();
        let groups: Vec<usize> = it.next().unwrap().split(',').map(|x| x.parse().unwrap()).collect();
        p1 += count(s, &groups);
        let s5 = vec![s; 5].join("?");
        p2 += count(&s5, &groups.repeat(5));
    }
    println!("{}", p1);
    println!("{}", p2);
}
