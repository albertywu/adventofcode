// Per column, the most common letter (part 1) and least common letter (part 2).
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let lines: Vec<&[u8]> = data.split_whitespace().map(|l| l.as_bytes()).collect();
    let (mut p1, mut p2) = (String::new(), String::new());
    for c in 0..lines[0].len() {
        let mut cnt = [0u32; 256];
        for l in &lines {
            cnt[l[c] as usize] += 1;
        }
        let present: Vec<usize> = (0..256).filter(|&i| cnt[i] > 0).collect();
        let hi = *present.iter().max_by_key(|&&i| cnt[i]).unwrap();
        let lo = *present.iter().min_by_key(|&&i| cnt[i]).unwrap();
        p1.push(hi as u8 as char);
        p2.push(lo as u8 as char);
    }
    println!("{}", p1);
    println!("{}", p2);
}
