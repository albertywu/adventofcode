// Row-by-row beam simulation with timeline counts per column: splits counted for p1, total timelines for p2.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let rows: Vec<&[u8]> = data.split_whitespace().map(|l| l.as_bytes()).collect();
    let w = rows[0].len();
    let mut beams = vec![0u64; w];
    beams[rows[0].iter().position(|&c| c == b'S').unwrap()] = 1;
    let mut splits = 0;
    for row in &rows[1..] {
        let mut nxt = vec![0u64; w];
        for x in 0..w {
            let c = beams[x];
            if c == 0 {
                continue;
            }
            if row[x] == b'^' {
                splits += 1;
                if x > 0 {
                    nxt[x - 1] += c;
                }
                if x + 1 < w {
                    nxt[x + 1] += c;
                }
            } else {
                nxt[x] += c;
            }
        }
        beams = nxt;
    }
    println!("{}", splits);
    println!("{}", beams.iter().sum::<u64>());
}
