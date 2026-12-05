// Day 17: simulate Tetris-like rocks with row bitmasks; for 10^12 rocks detect a repeat of
// (rock kind, jet index, top 40 rows) and extrapolate the height gained per cycle.
use std::collections::HashMap;
use std::fs;

const SHAPES: [&[u8]; 5] = [
    &[0b0011110],
    &[0b0001000, 0b0011100, 0b0001000],
    &[0b0011100, 0b0000100, 0b0000100],
    &[0b0010000, 0b0010000, 0b0010000, 0b0010000],
    &[0b0011000, 0b0011000],
];

fn hit(rows: &[u8], sh: &[u8], y: usize) -> bool {
    sh.iter().enumerate().any(|(k, &r)| y + k < rows.len() && rows[y + k] & r != 0)
}

fn height_after(jets: &[u8], n: u64) -> u64 {
    let mut rows: Vec<u8> = Vec::new();
    let (mut j, mut extra, mut i) = (0usize, 0u64, 0u64);
    let mut seen: HashMap<(u64, usize, Vec<u8>), (u64, u64)> = HashMap::new();
    while i < n {
        let mut shape: Vec<u8> = SHAPES[(i % 5) as usize].to_vec();
        let mut y = rows.len() + 3;
        loop {
            let push = jets[j];
            j = (j + 1) % jets.len();
            if push == b'<' {
                if !shape.iter().any(|r| r & 0b1000000 != 0) {
                    let moved: Vec<u8> = shape.iter().map(|r| r << 1).collect();
                    if !hit(&rows, &moved, y) {
                        shape = moved;
                    }
                }
            } else if !shape.iter().any(|r| r & 1 != 0) {
                let moved: Vec<u8> = shape.iter().map(|r| r >> 1).collect();
                if !hit(&rows, &moved, y) {
                    shape = moved;
                }
            }
            if y > 0 && !hit(&rows, &shape, y - 1) {
                y -= 1;
            } else {
                break;
            }
        }
        for (k, &r) in shape.iter().enumerate() {
            if y + k < rows.len() {
                rows[y + k] |= r;
            } else {
                rows.push(r);
            }
        }
        i += 1;
        let key = (i % 5, j, rows[rows.len().saturating_sub(40)..].to_vec());
        match seen.get(&key) {
            Some(&(pi, ph)) if extra == 0 => {
                let cycles = (n - i) / (i - pi);
                extra = cycles * (rows.len() as u64 - ph);
                i += cycles * (i - pi);
            }
            _ => {
                seen.insert(key, (i, rows.len() as u64));
            }
        }
    }
    rows.len() as u64 + extra
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(p).unwrap();
    let jets = text.trim().as_bytes();
    println!("{}", height_after(jets, 2022));
    println!("{}", height_after(jets, 1_000_000_000_000));
}
