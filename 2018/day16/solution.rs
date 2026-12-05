// Part 1: count samples matching >=3 of the 16 opcodes. Part 2: resolve opcode numbers by
// elimination over the samples, then run the test program and report register 0.
use std::fs;

fn run(op: usize, a: usize, b: usize, c: usize, r: [i64; 4]) -> [i64; 4] {
    let mut r = r;
    let (ra, rb) = (r.get(a).copied().unwrap_or(0), r.get(b).copied().unwrap_or(0));
    let (ia, ib) = (a as i64, b as i64);
    r[c] = match op {
        0 => ra + rb,
        1 => ra + ib,
        2 => ra * rb,
        3 => ra * ib,
        4 => ra & rb,
        5 => ra & ib,
        6 => ra | rb,
        7 => ra | ib,
        8 => ra,
        9 => ia,
        10 => (ia > rb) as i64,
        11 => (ra > ib) as i64,
        12 => (ra > rb) as i64,
        13 => (ia == rb) as i64,
        14 => (ra == ib) as i64,
        _ => (ra == rb) as i64,
    };
    r
}

fn nums(s: &str) -> Vec<usize> {
    s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.split('\n').collect();
    let mut possible = [0xFFFFu32; 16];
    let (mut i, mut p1) = (0, 0);
    while i < lines.len() && lines[i].starts_with("Before") {
        let (bf, ins, af) = (nums(lines[i]), nums(lines[i + 1]), nums(lines[i + 2]));
        let before: [i64; 4] = [bf[0] as i64, bf[1] as i64, bf[2] as i64, bf[3] as i64];
        let after: [i64; 4] = [af[0] as i64, af[1] as i64, af[2] as i64, af[3] as i64];
        let (mut mask, mut cnt) = (0u32, 0);
        for op in 0..16 {
            if run(op, ins[1], ins[2], ins[3], before) == after {
                mask |= 1 << op;
                cnt += 1;
            }
        }
        if cnt >= 3 {
            p1 += 1;
        }
        possible[ins[0]] &= mask;
        i += 4;
    }
    let mut mapping = [0usize; 16];
    let mut assigned = [false; 16];
    for _ in 0..16 {
        let n = (0..16).find(|&n| !assigned[n] && possible[n].count_ones() == 1).unwrap();
        let op = possible[n].trailing_zeros() as usize;
        mapping[n] = op;
        assigned[n] = true;
        for p in possible.iter_mut() {
            *p &= !(1 << op);
        }
    }
    let mut r = [0i64; 4];
    for l in &lines[i..] {
        if l.trim().is_empty() {
            continue;
        }
        let ins = nums(l);
        r = run(mapping[ins[0]], ins[1], ins[2], ins[3], r);
    }
    println!("{}", p1);
    println!("{}", r[0]);
}
