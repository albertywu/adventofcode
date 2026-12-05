// The input program is a hash loop that halts once r0 equals r3 at the single `eqrr 3 0 1` check
// (the only use of r0). Decompiled, with constants read from the input (seed = instruction 7,
// multiplier = instruction 11), each round is:
//   r4 = r3 | 65536; r3 = seed
//   repeat: r3 = ((r3 + (r4 & 255)) & 0xFFFFFF) * mult & 0xFFFFFF; stop if r4 < 256; r4 >>= 8
// The instruction 17-27 loop is just r4 //= 256, so it is replaced by a shift.
// Part 1: r3 at the first check (halts fastest). Part 2: last new r3 before the values repeat
// (halts after the most steps).
use std::collections::HashSet;
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let prog: Vec<Vec<&str>> = text.lines().skip(1).filter(|l| !l.trim().is_empty()).map(|l| l.split_whitespace().collect()).collect();
    assert!(prog[7][0] == "seti" && prog[11][0] == "muli" && prog[28][0] == "eqrr", "unexpected program");
    let seed: i64 = prog[7][1].parse().unwrap();
    let mult: i64 = prog[11][2].parse().unwrap();
    let (mut r3, mut first, mut last) = (0i64, None, 0i64);
    let mut seen = HashSet::new();
    loop {
        let mut r4 = r3 | 65536;
        r3 = seed;
        loop {
            r3 = (((r3 + (r4 & 255)) & 0xFFFFFF) * mult) & 0xFFFFFF;
            if r4 < 256 {
                break;
            }
            r4 >>= 8;
        }
        if first.is_none() {
            first = Some(r3);
        }
        if !seen.insert(r3) {
            break;
        }
        last = r3;
    }
    println!("{}", first.unwrap());
    println!("{}", last);
}
