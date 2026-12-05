// Run the dance once for part 1; for part 2 find the cycle length of the repeated dance and use 10^9 mod cycle.
use std::fs;

fn dance(s: &[u8], moves: &[String]) -> Vec<u8> {
    let n = s.len();
    let mut p = s.to_vec();
    for m in moves {
        let rest = &m[1..];
        match m.as_bytes()[0] {
            b's' => {
                let k = rest.parse::<usize>().unwrap() % n;
                p.rotate_right(k);
            }
            b'x' => {
                let (a, b) = rest.split_once('/').unwrap();
                p.swap(a.parse().unwrap(), b.parse().unwrap());
            }
            _ => {
                let (a, b) = rest.split_once('/').unwrap();
                let (a, b) = (a.as_bytes()[0], b.as_bytes()[0]);
                let i = p.iter().position(|&c| c == a).unwrap();
                let j = p.iter().position(|&c| c == b).unwrap();
                p.swap(i, j);
            }
        }
    }
    p
}

fn main() {
    let mut args = std::env::args().skip(1);
    let file = args.next().unwrap_or("input.txt".to_string());
    let n: usize = args.next().map(|x| x.parse().unwrap()).unwrap_or(16);
    let text = fs::read_to_string(file).unwrap();
    let moves: Vec<String> = text.trim().split(',').map(|s| s.to_string()).collect();
    let start: Vec<u8> = b"abcdefghijklmnop"[..n].to_vec();
    let mut seen = vec![start.clone()];
    let mut s = start.clone();
    loop {
        s = dance(&s, &moves);
        if s == start {
            break;
        }
        seen.push(s.clone());
    }
    println!("{}", String::from_utf8(dance(&start, &moves)).unwrap());
    println!("{}", String::from_utf8(seen[1_000_000_000 % seen.len()].clone()).unwrap());
}
