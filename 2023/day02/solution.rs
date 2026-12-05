// Day 2: per game take the max of each colour seen; part 1 checks against 12/13/14, part 2 sums the products.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0u32, 0u32);
    for line in data.lines().filter(|l| !l.is_empty()) {
        let t: Vec<&str> = line.split(|c: char| c == ':' || c == ';' || c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty()).collect();
        let mut mx = [0u32; 3]; // red, green, blue
        let mut i = 2;
        while i + 1 < t.len() {
            let n: u32 = t[i].parse().unwrap();
            let k = match t[i + 1] { "red" => 0, "green" => 1, _ => 2 };
            mx[k] = mx[k].max(n);
            i += 2;
        }
        if mx[0] <= 12 && mx[1] <= 13 && mx[2] <= 14 {
            p1 += t[1].parse::<u32>().unwrap();
        }
        p2 += mx[0] * mx[1] * mx[2];
    }
    println!("{}\n{}", p1, p2);
}
