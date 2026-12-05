// Day 14: simulate falling sand on a grid; part 1 stops when sand falls past the lowest rock, part 2 adds a floor.
use std::fs;

const W: usize = 1200;
const H: usize = 400;

fn simulate(rocks: &[Vec<bool>], maxy: usize, floor: bool) -> usize {
    let mut blocked = rocks.to_vec();
    let mut count = 0;
    let mut path = vec![(500usize, 0usize)];
    while let Some(&(x, y)) = path.last() {
        if !floor && y > maxy {
            break;
        }
        let mut moved = false;
        for nx in [x, x - 1, x + 1] {
            let ny = y + 1;
            if !blocked[nx][ny] && !(floor && ny == maxy + 2) {
                path.push((nx, ny));
                moved = true;
                break;
            }
        }
        if !moved {
            blocked[x][y] = true;
            count += 1;
            path.pop();
        }
    }
    count
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(p).unwrap();
    let mut rocks = vec![vec![false; H]; W];
    let mut maxy = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let pts: Vec<(usize, usize)> = line
            .split("->")
            .map(|s| {
                let (a, b) = s.trim().split_once(',').unwrap();
                (a.parse().unwrap(), b.parse().unwrap())
            })
            .collect();
        for w in pts.windows(2) {
            let ((x1, y1), (x2, y2)) = (w[0], w[1]);
            for x in x1.min(x2)..=x1.max(x2) {
                for y in y1.min(y2)..=y1.max(y2) {
                    rocks[x][y] = true;
                    maxy = maxy.max(y);
                }
            }
        }
    }
    println!("{}", simulate(&rocks, maxy, false));
    println!("{}", simulate(&rocks, maxy, true));
}
