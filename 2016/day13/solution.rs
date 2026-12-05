// BFS over the implicit maze; part 1 = steps to (31,39), part 2 = cells reachable within 50 steps.
use std::collections::{HashMap, VecDeque};

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let fav: i64 = std::fs::read_to_string(path).unwrap().trim().parse().unwrap();
    let is_open = |x: i64, y: i64| (x * x + 3 * x + 2 * x * y + y + y * y + fav).count_ones() % 2 == 0;
    let mut dist: HashMap<(i64, i64), i32> = HashMap::new();
    dist.insert((1, 1), 0);
    let mut q = VecDeque::new();
    q.push_back((1i64, 1i64));
    while let Some((x, y)) = q.pop_front() {
        let d = dist[&(x, y)];
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if nx >= 0 && ny >= 0 && !dist.contains_key(&(nx, ny)) && is_open(nx, ny) {
                dist.insert((nx, ny), d + 1);
                if d + 1 < 200 {
                    q.push_back((nx, ny));
                }
            }
        }
    }
    println!("{}", dist[&(31, 39)]);
    println!("{}", dist.values().filter(|&&d| d <= 50).count());
}
