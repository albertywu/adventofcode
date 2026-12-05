// Brute-force press time t: disc i (1-based) needs (start + t + i) % size == 0. Part 2 adds an 11-slot disc at 0.
fn first_time(ds: &[(u64, u64)]) -> u64 {
    (0..).find(|&t| ds.iter().enumerate().all(|(i, &(n, p))| (p + t + i as u64 + 1) % n == 0)).unwrap()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = std::fs::read_to_string(path).unwrap();
    let mut ds: Vec<(u64, u64)> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let nums: Vec<u64> = l
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            (nums[1], nums[3])
        })
        .collect();
    println!("{}", first_time(&ds));
    ds.push((11, 0));
    println!("{}", first_time(&ds));
}
