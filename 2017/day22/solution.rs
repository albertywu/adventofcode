// Langton-style walk over a sparse map of node states; part 1 has 2 states (10k bursts), part 2 has 4 (10M bursts).
use std::collections::HashMap;
use std::fs;

fn run(start: &HashMap<(i64, i64), u8>, c: (i64, i64), bursts: usize, part2: bool) -> usize {
    let mut grid = start.clone();
    let (mut x, mut y, mut dx, mut dy) = (c.0, c.1, 0i64, -1i64);
    let mut infected = 0;
    for _ in 0..bursts {
        let e = grid.entry((x, y)).or_insert(0);
        let mut s = *e;
        match s {
            0 => { let t = dx; dx = dy; dy = -t; }
            2 => { let t = dx; dx = -dy; dy = t; }
            3 => { dx = -dx; dy = -dy; }
            _ => {}
        }
        s = if part2 { (s + 1) % 4 } else if s == 0 { 2 } else { 0 };
        if s == 2 {
            infected += 1;
        }
        *e = s;
        x += dx;
        y += dy;
    }
    infected
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let rows: Vec<&str> = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    // states: 0 clean, 1 weakened, 2 infected, 3 flagged
    let mut start = HashMap::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '#' {
                start.insert((x as i64, y as i64), 2u8);
            }
        }
    }
    let c = ((rows[0].len() / 2) as i64, (rows.len() / 2) as i64);
    println!("{}", run(&start, c, 10000, false));
    println!("{}", run(&start, c, 10_000_000, true));
}
