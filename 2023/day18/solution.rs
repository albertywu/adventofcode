// Day 18: area of the dug loop = shoelace area + half the perimeter + 1 (Pick's theorem). Part 2 decodes steps from the hex colour.
use std::env;
use std::fs;

fn area(steps: &[(i64, i64, i64)]) -> i64 {
    let (mut x, mut y, mut twice, mut perim) = (0i64, 0i64, 0i64, 0i64);
    for &(dx, dy, n) in steps {
        let (nx, ny) = (x + dx * n, y + dy * n);
        twice += x * ny - nx * y;
        perim += n;
        x = nx;
        y = ny;
    }
    twice.abs() / 2 + perim / 2 + 1
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let hex = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let (mut s1, mut s2) = (Vec::new(), Vec::new());
    for line in data.lines().filter(|l| !l.is_empty()) {
        let f: Vec<&str> = line.split_whitespace().collect();
        let d = match f[0] {
            "R" => (1, 0),
            "D" => (0, 1),
            "L" => (-1, 0),
            _ => (0, -1),
        };
        s1.push((d.0, d.1, f[1].parse::<i64>().unwrap()));
        let col = f[2].trim_matches(|c| c == '(' || c == ')' || c == '#');
        let h = hex[(col.as_bytes()[5] - b'0') as usize];
        s2.push((h.0, h.1, i64::from_str_radix(&col[..5], 16).unwrap()));
    }
    println!("{}\n{}", area(&s1), area(&s2));
}
