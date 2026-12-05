// Flood-fill regions; perimeter = plot edges facing a different plant, sides = number of region corners.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let g: Vec<&[u8]> = data.split_whitespace().map(|l| l.as_bytes()).collect();
    let (r_n, c_n) = (g.len() as i32, g[0].len() as i32);
    let at = |r: i32, c: i32| -> u8 {
        if r >= 0 && r < r_n && c >= 0 && c < c_n { g[r as usize][c as usize] } else { 0 }
    };
    let mut seen = vec![vec![false; c_n as usize]; r_n as usize];
    let orth = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let diag = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
    let (mut p1, mut p2) = (0usize, 0usize);
    for sr in 0..r_n {
        for sc in 0..c_n {
            if seen[sr as usize][sc as usize] {
                continue;
            }
            let ch = at(sr, sc);
            seen[sr as usize][sc as usize] = true;
            let mut stack = vec![(sr, sc)];
            let mut cells = vec![];
            while let Some((r, c)) = stack.pop() {
                cells.push((r, c));
                for (dr, dc) in orth {
                    let (nr, nc) = (r + dr, c + dc);
                    if at(nr, nc) == ch && !seen[nr as usize][nc as usize] {
                        seen[nr as usize][nc as usize] = true;
                        stack.push((nr, nc));
                    }
                }
            }
            let (mut perim, mut corners) = (0usize, 0usize);
            for &(r, c) in &cells {
                for (dr, dc) in orth {
                    if at(r + dr, c + dc) != ch {
                        perim += 1;
                    }
                }
                // corners: for each diagonal direction, check the two orthogonal neighbours and the diagonal
                for (dr, dc) in diag {
                    let a = at(r + dr, c) == ch;
                    let b = at(r, c + dc) == ch;
                    let d = at(r + dr, c + dc) == ch;
                    if (!a && !b) || (a && b && !d) {
                        corners += 1;
                    }
                }
            }
            p1 += cells.len() * perim;
            p2 += cells.len() * corners;
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
