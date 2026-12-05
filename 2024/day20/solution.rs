// Walk the single path to get each track cell's distance; a cheat of length d<=L from a to b saves dist[b]-dist[a]-d.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(path).unwrap();
    let g: Vec<&[u8]> = text.split_whitespace().map(|l| l.as_bytes()).collect();
    let (h, w) = (g.len() as i32, g[0].len() as i32);
    let mut dist = vec![-1i32; (h * w) as usize];
    let mut s = 0;
    for r in 0..h {
        for c in 0..w {
            if g[r as usize][c as usize] == b'S' {
                s = r * w + c;
            }
        }
    }
    dist[s as usize] = 0;
    let mut q = vec![s];
    let mut i = 0;
    while i < q.len() {
        let p = q[i];
        i += 1;
        let (r, c) = (p / w, p % w);
        for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nr, nc) = (r + dr, c + dc);
            if g[nr as usize][nc as usize] != b'#' && dist[(nr * w + nc) as usize] < 0 {
                dist[(nr * w + nc) as usize] = dist[p as usize] + 1;
                q.push(nr * w + nc);
            }
        }
    }
    let count = |l: i32| -> usize {
        let mut t = 0;
        for &p in &q {
            let (r, c) = (p / w, p % w);
            for dr in -l..=l {
                let nr = r + dr;
                if nr < 0 || nr >= h {
                    continue;
                }
                let rem = l - dr.abs();
                for dc in -rem..=rem {
                    let nc = c + dc;
                    let m = dr.abs() + dc.abs();
                    if m < 2 || nc < 0 || nc >= w {
                        continue;
                    }
                    let e = dist[(nr * w + nc) as usize];
                    if e >= 0 && e - dist[p as usize] - m >= 100 {
                        t += 1;
                    }
                }
            }
        }
        t
    };
    println!("{}", count(2));
    println!("{}", count(20));
}
