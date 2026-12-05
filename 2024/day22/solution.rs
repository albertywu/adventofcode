// Part 1: simulate 2000 steps. Part 2: per buyer, record the price at the first occurrence of each 4-change window; sum and take max.
fn step(mut x: u64) -> u64 {
    const MASK: u64 = (1 << 24) - 1;
    x = ((x << 6) ^ x) & MASK;
    x = (x >> 5) ^ x;
    ((x << 11) ^ x) & MASK
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = std::fs::read_to_string(path).unwrap();
    const SIZE: usize = 19 * 19 * 19 * 19;
    let mut sums = vec![0u64; SIZE];
    let mut total = 0u64;
    for tok in text.split_whitespace() {
        let mut x: u64 = tok.parse().unwrap();
        let mut prev = (x % 10) as usize;
        let mut key = 0usize;
        let mut seen = vec![false; SIZE];
        for i in 1..=2000 {
            x = step(x);
            let p = (x % 10) as usize;
            key = (key * 19 + (p + 9 - prev)) % SIZE;
            prev = p;
            if i >= 4 && !seen[key] {
                seen[key] = true;
                sums[key] += p as u64;
            }
        }
        total += x;
    }
    println!("{}", total);
    println!("{}", sums.iter().max().unwrap());
}
