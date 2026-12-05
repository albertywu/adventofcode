// Day 20: mix a circular list by moving each original element by its value (mod n-1) in original order.
use std::fs;

fn grove(nums: &[i64], key: i64, rounds: usize) -> i64 {
    let n = nums.len();
    let vals: Vec<i64> = nums.iter().map(|v| v * key).collect();
    let mut order: Vec<usize> = (0..n).collect();
    let m = (n - 1) as i64;
    for _ in 0..rounds {
        for i in 0..n {
            let p = order.iter().position(|&x| x == i).unwrap();
            order.remove(p);
            let np = ((p as i64 + vals[i]).rem_euclid(m)) as usize;
            order.insert(np, i);
        }
    }
    let zero = nums.iter().position(|&v| v == 0).unwrap();
    let z = order.iter().position(|&x| x == zero).unwrap();
    [1000, 2000, 3000].iter().map(|k| vals[order[(z + k) % n]]).sum()
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(p).unwrap();
    let nums: Vec<i64> = text.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().parse().unwrap()).collect();
    println!("{}", grove(&nums, 1, 1));
    println!("{}", grove(&nums, 811589153, 10));
}
