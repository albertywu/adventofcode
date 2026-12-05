// Day 11: cellular automaton on seats. Part 1 counts 8 neighbours (leave at 4); part 2 looks along each ray to the first seat (leave at 5).
use std::env;
use std::fs;

fn settle(grid: &[&[u8]], sight: bool, limit: usize) -> usize {
    let (h, w) = (grid.len() as i32, grid[0].len() as i32);
    let inside = |y: i32, x: i32| y >= 0 && y < h && x >= 0 && x < w;
    let mut seats = Vec::new();
    let mut idx = vec![usize::MAX; (h * w) as usize];
    for y in 0..h {
        for x in 0..w {
            if grid[y as usize][x as usize] != b'.' {
                idx[(y * w + x) as usize] = seats.len();
                seats.push((y, x));
            }
        }
    }
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); seats.len()];
    for (i, &(y, x)) in seats.iter().enumerate() {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dy == 0 && dx == 0 {
                    continue;
                }
                let (mut ny, mut nx) = (y + dy, x + dx);
                while sight && inside(ny, nx) && grid[ny as usize][nx as usize] == b'.' {
                    ny += dy;
                    nx += dx;
                }
                if inside(ny, nx) && grid[ny as usize][nx as usize] != b'.' {
                    nb[i].push(idx[(ny * w + nx) as usize]);
                }
            }
        }
    }
    let mut occ = vec![false; seats.len()];
    loop {
        let next: Vec<bool> = (0..seats.len())
            .map(|i| {
                let n = nb[i].iter().filter(|&&j| occ[j]).count();
                if occ[i] { n < limit } else { n == 0 }
            })
            .collect();
        if next == occ {
            return occ.iter().filter(|&&o| o).count();
        }
        occ = next;
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let grid: Vec<&[u8]> = text.split_whitespace().map(|l| l.as_bytes()).collect();
    println!("{}", settle(&grid, false, 4));
    println!("{}", settle(&grid, true, 5));
}
