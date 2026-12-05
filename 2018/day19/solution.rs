// Opcode machine with a bound instruction pointer. Part 1: run the program to halt.
// Part 2: with r0=1 the program first computes a big target number into a register (init code),
// then loops to sum its divisors. Run until the main loop is entered (ip back at 1), take the
// largest register as the target, and sum its divisors directly.
use std::fs;

struct Ins {
    op: String,
    a: i64,
    b: i64,
    c: usize,
}

fn execute(i: &Ins, r: &mut [i64; 6]) {
    let ra = if (0..6).contains(&i.a) { r[i.a as usize] } else { 0 };
    let rb = if (0..6).contains(&i.b) { r[i.b as usize] } else { 0 };
    let (a, b) = (i.a, i.b);
    r[i.c] = match i.op.as_str() {
        "addr" => ra + rb,
        "addi" => ra + b,
        "mulr" => ra * rb,
        "muli" => ra * b,
        "banr" => ra & rb,
        "bani" => ra & b,
        "borr" => ra | rb,
        "bori" => ra | b,
        "setr" => ra,
        "seti" => a,
        "gtir" => (a > rb) as i64,
        "gtri" => (ra > b) as i64,
        "gtrr" => (ra > rb) as i64,
        "eqir" => (a == rb) as i64,
        "eqri" => (ra == b) as i64,
        "eqrr" => (ra == rb) as i64,
        _ => panic!("bad op"),
    };
}

fn run(prog: &[Ins], ipreg: usize, r0: i64, stop_at_loop: bool) -> [i64; 6] {
    let mut r = [0i64; 6];
    r[0] = r0;
    let (mut ip, mut steps) = (0i64, 0);
    while ip >= 0 && (ip as usize) < prog.len() {
        if stop_at_loop && ip == 1 && steps > 1 {
            return r;
        }
        r[ipreg] = ip;
        execute(&prog[ip as usize], &mut r);
        ip = r[ipreg] + 1;
        steps += 1;
    }
    r
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut lines = text.lines();
    let ipreg: usize = lines.next().unwrap().split_whitespace().nth(1).unwrap().parse().unwrap();
    let prog: Vec<Ins> = lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            Ins { op: f[0].to_string(), a: f[1].parse().unwrap(), b: f[2].parse().unwrap(), c: f[3].parse().unwrap() }
        })
        .collect();
    println!("{}", run(&prog, ipreg, 0, false)[0]);
    let n = *run(&prog, ipreg, 1, true).iter().max().unwrap();
    let sum: i64 = (1..=n).filter(|d| n % d == 0).sum();
    println!("{}", sum);
}
