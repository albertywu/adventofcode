// Two LCG generators (mod 2^31-1); part 2 filters A to multiples of 4 and B to multiples of 8.
use std::fs;

const M: u64 = 2147483647;

fn judge(mut a: u64, mut b: u64, pairs: u32, ma: u64, mb: u64) -> u32 {
    let mut count = 0;
    for _ in 0..pairs {
        a = a * 16807 % M;
        while a & ma != 0 {
            a = a * 16807 % M;
        }
        b = b * 48271 % M;
        while b & mb != 0 {
            b = b * 48271 % M;
        }
        if a & 0xFFFF == b & 0xFFFF {
            count += 1;
        }
    }
    count
}

fn main() {
    let file = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(file).unwrap();
    let nums: Vec<u64> = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    println!("{}", judge(nums[0], nums[1], 40_000_000, 0, 0));
    println!("{}", judge(nums[0], nums[1], 5_000_000, 3, 7));
}
