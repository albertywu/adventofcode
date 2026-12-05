// Part 1: interpreter. Part 2: the program consumes A three bits per loop, so build A from the
// most significant octal digit down, keeping candidates whose output equals the program's tail.
use std::env;
use std::fs;

fn run(prog: &[usize], mut a: i64, mut b: i64, mut c: i64) -> Vec<usize> {
    let mut out = vec![];
    let mut ip = 0;
    while ip + 1 < prog.len() {
        let (op, arg) = (prog[ip], prog[ip + 1]);
        let combo = [0, 1, 2, 3, a, b, c, 0][arg];
        ip += 2;
        match op {
            0 => a >>= combo,
            1 => b ^= arg as i64,
            2 => b = combo & 7,
            3 => {
                if a != 0 {
                    ip = arg
                }
            }
            4 => b ^= c,
            5 => out.push((combo & 7) as usize),
            6 => b = a >> combo,
            _ => c = a >> combo,
        }
    }
    out
}

fn search(prog: &[usize], b0: i64, c0: i64, a: i64, i: isize) -> Option<i64> {
    if i < 0 {
        return Some(a);
    }
    for k in 0..8 {
        let cand = a * 8 + k;
        if cand != 0 && run(prog, cand, b0, c0) == prog[i as usize..] {
            if let Some(r) = search(prog, b0, c0, cand, i - 1) {
                return Some(r);
            }
        }
    }
    None
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut regs = vec![];
    let mut prog: Vec<usize> = vec![];
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("Program: ") {
            prog = v.split(',').map(|s| s.parse().unwrap()).collect();
        } else if let Some((_, v)) = line.split_once(": ") {
            regs.push(v.trim().parse::<i64>().unwrap());
        }
    }
    let out: Vec<String> = run(&prog, regs[0], regs[1], regs[2]).iter().map(|v| v.to_string()).collect();
    println!("{}", out.join(","));
    match search(&prog, regs[1], regs[2], 0, prog.len() as isize - 1) {
        Some(r) => println!("{}", r),
        None => println!("-1"),
    }
}
