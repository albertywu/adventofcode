// Brute force the bounding box: nearest-point ownership (border owners are infinite) and total-distance region.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let pts: Vec<(i64, i64)> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut it = l.split(',').map(|s| s.trim().parse::<i64>().unwrap());
            (it.next().unwrap(), it.next().unwrap())
        })
        .collect();
    let limit: i64 = if pts.len() > 10 { 10000 } else { 32 }; // the puzzle example uses 32
    let x0 = pts.iter().map(|p| p.0).min().unwrap();
    let x1 = pts.iter().map(|p| p.0).max().unwrap();
    let y0 = pts.iter().map(|p| p.1).min().unwrap();
    let y1 = pts.iter().map(|p| p.1).max().unwrap();
    let mut area = vec![0usize; pts.len()];
    let mut infinite = vec![false; pts.len()];
    let mut region = 0;
    let margin = limit / pts.len() as i64 + 1;
    for y in y0 - margin..=y1 + margin {
        for x in x0 - margin..=x1 + margin {
            let (mut sum, mut mn, mut cnt, mut owner) = (0, i64::MAX, 0, 0);
            for (i, p) in pts.iter().enumerate() {
                let d = (x - p.0).abs() + (y - p.1).abs();
                sum += d;
                if d < mn {
                    mn = d;
                    cnt = 1;
                    owner = i;
                } else if d == mn {
                    cnt += 1;
                }
            }
            if sum < limit {
                region += 1;
            }
            if x >= x0 && x <= x1 && y >= y0 && y <= y1 && cnt == 1 {
                area[owner] += 1;
                if x == x0 || x == x1 || y == y0 || y == y1 {
                    infinite[owner] = true;
                }
            }
        }
    }
    let best = (0..pts.len()).filter(|&i| !infinite[i]).map(|i| area[i]).max().unwrap();
    println!("{}", best);
    println!("{}", region);
}
