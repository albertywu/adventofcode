// Knot hash: p1 = one round on comma-separated lengths; p2 = 64 rounds on ASCII bytes + suffix, xor-densed to hex.
use std::fs;

fn rounds(lengths: &[usize], n: usize) -> Vec<usize> {
    let mut lst: Vec<usize> = (0..256).collect();
    let (mut pos, mut skip) = (0usize, 0usize);
    for _ in 0..n {
        for &l in lengths {
            for i in 0..l / 2 {
                lst.swap((pos + i) % 256, (pos + l - 1 - i) % 256);
            }
            pos = (pos + l + skip) % 256;
            skip += 1;
        }
    }
    lst
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let raw = data.trim();
    let nums: Vec<usize> = raw.split(',').map(|s| s.trim().parse().unwrap()).collect();
    let l = rounds(&nums, 1);
    println!("{}", l[0] * l[1]);
    let mut bs: Vec<usize> = raw.bytes().map(|b| b as usize).collect();
    bs.extend([17, 31, 73, 47, 23]);
    let sparse = rounds(&bs, 64);
    let mut out = String::new();
    for i in 0..16 {
        let x = sparse[i * 16..(i + 1) * 16].iter().fold(0, |a, b| a ^ b);
        out += &format!("{:02x}", x);
    }
    println!("{}", out);
}
