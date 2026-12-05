// Summed-area table over the 300x300 power grid; check every square size for the maximum total.
use std::env;
use std::fs;

const N: usize = 300;

fn best(sat: &Vec<Vec<i64>>, lo: usize, hi: usize) -> (usize, usize, usize) {
    let (mut bt, mut bx, mut by, mut bs) = (i64::MIN, 0, 0, 0);
    for s in lo..=hi {
        for y in s..=N {
            for x in s..=N {
                let t = sat[y][x] - sat[y - s][x] - sat[y][x - s] + sat[y - s][x - s];
                if t > bt {
                    bt = t;
                    bx = x - s + 1;
                    by = y - s + 1;
                    bs = s;
                }
            }
        }
    }
    (bx, by, bs)
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let serial: i64 = fs::read_to_string(path).unwrap().trim().parse().unwrap();
    let mut sat = vec![vec![0i64; N + 1]; N + 1];
    for y in 1..=N {
        for x in 1..=N {
            let rack = x as i64 + 10;
            let p = (rack * y as i64 + serial) * rack / 100 % 10 - 5;
            sat[y][x] = p + sat[y - 1][x] + sat[y][x - 1] - sat[y - 1][x - 1];
        }
    }
    let (x, y, _) = best(&sat, 3, 3);
    println!("{},{}", x, y);
    let (x, y, s) = best(&sat, 1, N);
    println!("{},{},{}", x, y, s);
}
