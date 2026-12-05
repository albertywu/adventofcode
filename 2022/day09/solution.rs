// Simulate a rope of N knots; each knot follows the one before it by sign-clamped steps. Count distinct tail cells (N=2, N=10).
use std::collections::HashSet;
use std::env;
use std::fs;

fn simulate(moves: &[(char, i32)], n: usize) -> usize {
    let mut knots = vec![(0i32, 0i32); n];
    let mut seen: HashSet<(i32, i32)> = HashSet::new();
    seen.insert((0, 0));
    for &(d, k) in moves {
        let (dx, dy) = match d {
            'R' => (1, 0),
            'L' => (-1, 0),
            'U' => (0, 1),
            _ => (0, -1),
        };
        for _ in 0..k {
            knots[0].0 += dx;
            knots[0].1 += dy;
            for i in 1..n {
                let ddx = knots[i - 1].0 - knots[i].0;
                let ddy = knots[i - 1].1 - knots[i].1;
                if ddx.abs() > 1 || ddy.abs() > 1 {
                    knots[i].0 += ddx.signum();
                    knots[i].1 += ddy.signum();
                }
            }
            seen.insert(knots[n - 1]);
        }
    }
    seen.len()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let moves: Vec<(char, i32)> = data
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| (l.chars().next().unwrap(), l[2..].parse().unwrap()))
        .collect();
    println!("{}", simulate(&moves, 2));
    println!("{}", simulate(&moves, 10));
}
