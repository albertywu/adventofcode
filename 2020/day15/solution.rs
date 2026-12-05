// Memory game: vec of last-spoken turn per number; run to turn 2020 and 30000000.
use std::fs;

fn play(nums: &[usize], n: usize) -> usize {
    let mut last = vec![0u32; n];
    for (i, &x) in nums[..nums.len() - 1].iter().enumerate() {
        last[x] = (i + 1) as u32;
    }
    let mut cur = nums[nums.len() - 1];
    for t in nums.len()..n {
        let nxt = if last[cur] != 0 { t - last[cur] as usize } else { 0 };
        last[cur] = t as u32;
        cur = nxt;
    }
    cur
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let nums: Vec<usize> = data.trim().split(',').map(|x| x.parse().unwrap()).collect();
    println!("{}", play(&nums, 2020));
    println!("{}", play(&nums, 30000000));
}
