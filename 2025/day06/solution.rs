// Split the worksheet into problems at all-space columns; p1 reads numbers by row, p2 by column.
use std::env;
use std::fs;

fn apply(op: u8, nums: &[i64]) -> i64 {
    if op == b'+' { nums.iter().sum() } else { nums.iter().product() }
}

fn num(s: &[u8]) -> i64 {
    String::from_utf8_lossy(s).trim().parse().unwrap()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut lines: Vec<Vec<u8>> = data.split('\n').map(|l| l.as_bytes().to_vec()).collect();
    while lines.last().map_or(false, |l| l.iter().all(|&c| c == b' ')) {
        lines.pop();
    }
    let w = lines.iter().map(|l| l.len()).max().unwrap();
    for l in lines.iter_mut() {
        l.resize(w, b' ');
    }
    let r = lines.len() - 1;
    let (mut p1, mut p2) = (0i64, 0i64);
    let mut start: Option<usize> = None;
    for x in 0..=w {
        let blank = x == w || lines.iter().all(|l| l[x] == b' ');
        if !blank && start.is_none() {
            start = Some(x);
        }
        if blank {
            if let Some(s) = start.take() {
                let op = lines[r][s];
                let rows: Vec<i64> = (0..r).map(|i| num(&lines[i][s..x])).collect();
                let cols: Vec<i64> = (s..x)
                    .map(|c| num(&(0..r).map(|i| lines[i][c]).collect::<Vec<u8>>()))
                    .collect();
                p1 += apply(op, &rows);
                p2 += apply(op, &cols);
            }
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
