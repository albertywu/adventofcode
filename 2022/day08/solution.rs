// For each tree look in 4 directions: visible if all trees on one side are shorter (p1); scenic score = product of view distances (p2).
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let g: Vec<&[u8]> = data.lines().filter(|l| !l.is_empty()).map(|l| l.as_bytes()).collect();
    let (rows, cols) = (g.len() as i32, g[0].len() as i32);
    let (mut p1, mut p2) = (0, 0i64);
    for r in 0..rows {
        for c in 0..cols {
            let h = g[r as usize][c as usize];
            let (mut visible, mut score) = (false, 1i64);
            for (dr, dc) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let (mut rr, mut cc, mut dist, mut blocked) = (r + dr, c + dc, 0, false);
                while rr >= 0 && rr < rows && cc >= 0 && cc < cols {
                    dist += 1;
                    if g[rr as usize][cc as usize] >= h {
                        blocked = true;
                        break;
                    }
                    rr += dr;
                    cc += dc;
                }
                if !blocked {
                    visible = true;
                }
                score *= dist;
            }
            if visible {
                p1 += 1;
            }
            p2 = p2.max(score);
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
