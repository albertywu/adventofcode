// Day 9: part 1 compacts block by block with two pointers; part 2 moves whole files (highest id first) into the leftmost fitting gap.
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let s = s.trim().as_bytes();
    let mut blocks: Vec<i64> = vec![];
    let (mut files, mut gaps): (Vec<(i64, i64)>, Vec<(i64, i64)>) = (vec![], vec![]);
    for (i, &ch) in s.iter().enumerate() {
        let n = (ch - b'0') as i64;
        let v = if i % 2 == 0 { files.push((blocks.len() as i64, n)); (i / 2) as i64 } else { gaps.push((blocks.len() as i64, n)); -1 };
        for _ in 0..n { blocks.push(v); }
    }
    let mut b = blocks.clone();
    let (mut i, mut j) = (0usize, b.len() - 1);
    loop {
        while i < j && b[i] != -1 { i += 1; }
        while i < j && b[j] == -1 { j -= 1; }
        if i >= j { break; }
        b[i] = b[j]; b[j] = -1;
    }
    let p1: i64 = b.iter().enumerate().filter(|(_, &v)| v >= 0).map(|(k, &v)| k as i64 * v).sum();
    println!("{}", p1);
    let mut p2 = 0i64;
    for fid in (0..files.len()).rev() {
        let (mut pos, n) = files[fid];
        for g in gaps.iter_mut() {
            if g.0 >= pos { break; }
            if g.1 >= n { pos = g.0; g.0 += n; g.1 -= n; break; }
        }
        p2 += fid as i64 * (pos * n + n * (n - 1) / 2);
    }
    println!("{}", p2);
}
