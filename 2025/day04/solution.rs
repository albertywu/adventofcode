// Count '@' cells with <4 neighbouring '@' (p1); p2 repeatedly removes them until stable.
use std::env;
use std::fs;

fn removable(g: &Vec<Vec<u8>>) -> Vec<(usize, usize)> {
    let (h, w) = (g.len() as i32, g[0].len() as i32);
    let mut out = vec![];
    for y in 0..h {
        for x in 0..w {
            if g[y as usize][x as usize] != b'@' {
                continue;
            }
            let mut n = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (yy, xx) = (y + dy, x + dx);
                    if (dy != 0 || dx != 0) && yy >= 0 && yy < h && xx >= 0 && xx < w && g[yy as usize][xx as usize] == b'@' {
                        n += 1;
                    }
                }
            }
            if n < 4 {
                out.push((y as usize, x as usize));
            }
        }
    }
    out
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut g: Vec<Vec<u8>> = data.split_whitespace().map(|l| l.bytes().collect()).collect();
    let mut batch = removable(&g);
    println!("{}", batch.len());
    let mut total = 0;
    while !batch.is_empty() {
        total += batch.len();
        for &(y, x) in &batch {
            g[y][x] = b'.';
        }
        batch = removable(&g);
    }
    println!("{}", total);
}
