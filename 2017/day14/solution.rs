// Build the 128x128 grid from knot hashes (rows keyed "key-N"), count set bits, then count 4-connected regions by flood fill.
use std::fs;

fn knot_hash(s: &str) -> [u8; 16] {
    let mut lengths: Vec<usize> = s.bytes().map(|b| b as usize).collect();
    lengths.extend([17, 31, 73, 47, 23]);
    let mut lst: Vec<u8> = (0..=255).collect();
    let (mut pos, mut skip) = (0usize, 0usize);
    for _ in 0..64 {
        for &ln in &lengths {
            for i in 0..ln / 2 {
                lst.swap((pos + i) % 256, (pos + ln - 1 - i) % 256);
            }
            pos = (pos + ln + skip) % 256;
            skip += 1;
        }
    }
    let mut out = [0u8; 16];
    for (i, v) in lst.iter().enumerate() {
        out[i / 16] ^= v;
    }
    out
}

fn main() {
    let file = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let key = fs::read_to_string(file).unwrap().trim().to_string();
    let mut grid = vec![vec![false; 128]; 128];
    let mut p1 = 0;
    for r in 0..128 {
        let h = knot_hash(&format!("{}-{}", key, r));
        for (i, b) in h.iter().enumerate() {
            for k in 0..8 {
                if (b >> (7 - k)) & 1 == 1 {
                    grid[r][i * 8 + k] = true;
                    p1 += 1;
                }
            }
        }
    }
    let mut regions = 0;
    for r in 0..128 {
        for c in 0..128 {
            if !grid[r][c] {
                continue;
            }
            regions += 1;
            grid[r][c] = false;
            let mut stack = vec![(r as i32, c as i32)];
            while let Some((y, x)) = stack.pop() {
                for (dy, dx) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (ny, nx) = (y + dy, x + dx);
                    if (0..128).contains(&ny) && (0..128).contains(&nx) && grid[ny as usize][nx as usize] {
                        grid[ny as usize][nx as usize] = false;
                        stack.push((ny, nx));
                    }
                }
            }
        }
    }
    println!("{}", p1);
    println!("{}", regions);
}
