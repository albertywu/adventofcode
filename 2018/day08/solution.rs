// Recursive parse of the tree: returns (metadata sum, node value) for each node.
use std::env;
use std::fs;

fn parse(nums: &[usize], pos: &mut usize) -> (usize, usize) {
    let (nc, nm) = (nums[*pos], nums[*pos + 1]);
    *pos += 2;
    let mut kids = Vec::new();
    let mut total = 0;
    for _ in 0..nc {
        let (s, v) = parse(nums, pos);
        total += s;
        kids.push(v);
    }
    let meta = &nums[*pos..*pos + nm];
    *pos += nm;
    let msum: usize = meta.iter().sum();
    total += msum;
    let value = if nc == 0 {
        msum
    } else {
        meta.iter().filter(|&&m| m >= 1 && m <= nc).map(|&m| kids[m - 1]).sum()
    };
    (total, value)
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let nums: Vec<usize> = text.split_whitespace().map(|s| s.parse().unwrap()).collect();
    let mut pos = 0;
    let (t, v) = parse(&nums, &mut pos);
    println!("{}", t);
    println!("{}", v);
}
