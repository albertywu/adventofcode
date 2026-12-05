// Part 1: count ids with a letter appearing exactly 2x / 3x. Part 2: find the pair differing in one position.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let ids: Vec<&[u8]> = text.split_whitespace().map(|s| s.as_bytes()).collect();
    let (mut c2, mut c3) = (0, 0);
    for s in &ids {
        let mut cnt = [0; 256];
        for &b in s.iter() {
            cnt[b as usize] += 1;
        }
        if cnt.contains(&2) { c2 += 1; }
        if cnt.contains(&3) { c3 += 1; }
    }
    println!("{}", c2 * c3);
    for i in 0..ids.len() {
        for j in i + 1..ids.len() {
            let (a, b) = (ids[i], ids[j]);
            let diffs: Vec<usize> = (0..a.len()).filter(|&k| a[k] != b[k]).collect();
            if diffs.len() == 1 {
                let common: Vec<u8> = (0..a.len()).filter(|&k| k != diffs[0]).map(|k| a[k]).collect();
                println!("{}", String::from_utf8(common).unwrap());
                return;
            }
        }
    }
}
