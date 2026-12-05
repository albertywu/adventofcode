// Cellular automaton. Part 1: 10 steps. Part 2: 1e9 steps via cycle detection on grid states.
use std::collections::HashMap;
use std::fs;

fn step(g: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let (h, w) = (g.len() as i32, g[0].len() as i32);
    let mut out = g.to_vec();
    for r in 0..h {
        for c in 0..w {
            let (mut t, mut y) = (0, 0);
            for dr in -1..=1 {
                for dc in -1..=1 {
                    let (rr, cc) = (r + dr, c + dc);
                    if (dr == 0 && dc == 0) || rr < 0 || rr >= h || cc < 0 || cc >= w {
                        continue;
                    }
                    match g[rr as usize][cc as usize] {
                        b'|' => t += 1,
                        b'#' => y += 1,
                        _ => {}
                    }
                }
            }
            let ch = g[r as usize][c as usize];
            out[r as usize][c as usize] = match ch {
                b'.' => if t >= 3 { b'|' } else { b'.' },
                b'|' => if y >= 3 { b'#' } else { b'|' },
                _ => if y >= 1 && t >= 1 { b'#' } else { b'.' },
            };
        }
    }
    out
}

fn value(g: &[Vec<u8>]) -> usize {
    let t = g.iter().flatten().filter(|&&c| c == b'|').count();
    let y = g.iter().flatten().filter(|&&c| c == b'#').count();
    t * y
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut g: Vec<Vec<u8>> = text.lines().filter(|l| !l.is_empty()).map(|l| l.bytes().collect()).collect();
    let mut seen: HashMap<Vec<Vec<u8>>, usize> = HashMap::new();
    let mut vals: Vec<usize> = Vec::new();
    let mut p1: Option<usize> = None;
    let mut i = 0;
    let (p2, start);
    loop {
        if i == 10 {
            p1 = Some(value(&g));
        }
        if let Some(&s) = seen.get(&g) {
            start = s;
            p2 = vals[s + (1_000_000_000 - s) % (i - s)];
            break;
        }
        seen.insert(g.clone(), i);
        vals.push(value(&g));
        g = step(&g);
        i += 1;
    }
    let p1 = p1.unwrap_or_else(|| if 10 < vals.len() { vals[10] } else { vals[start + (10 - start) % (i - start)] });
    println!("{}", p1);
    println!("{}", p2);
}
