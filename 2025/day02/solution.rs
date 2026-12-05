// Brute force every ID in each range; check if the string is a block repeated twice (p1) or 2+ times (p2).
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0u64, 0u64);
    for r in data.trim().split(',') {
        let (a, b) = r.split_once('-').unwrap();
        let (a, b): (u64, u64) = (a.parse().unwrap(), b.parse().unwrap());
        for n in a..=b {
            let s = n.to_string();
            let s = s.as_bytes();
            let l = s.len();
            if l % 2 == 0 && s[..l / 2] == s[l / 2..] {
                p1 += n;
            }
            for k in 1..=l / 2 {
                if l % k == 0 && (k..l).all(|i| s[i] == s[i - k]) {
                    p2 += n;
                    break;
                }
            }
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
