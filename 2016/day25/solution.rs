// Assembunny interpreter with out; try a = 1, 2, ... and accept the first whose output alternates 0,1 until a machine state repeats.
use std::collections::HashSet;
use std::env;
use std::fs;

// Arg is a register index or an immediate value.
#[derive(Clone, Copy)]
enum Arg {
    Reg(usize),
    Imm(i64),
}

struct Ins {
    op: String,
    a: Arg,
    b: Arg,
}

fn parse_arg(s: &str) -> Arg {
    match s.as_bytes() {
        [c @ b'a'..=b'd'] => Arg::Reg((c - b'a') as usize),
        _ => Arg::Imm(s.parse().unwrap()),
    }
}

fn val(reg: &[i64; 4], x: Arg) -> i64 {
    match x {
        Arg::Reg(r) => reg[r],
        Arg::Imm(v) => v,
    }
}

fn signal_ok(prog: &[Ins], a: i64) -> bool {
    let mut reg = [a, 0, 0, 0];
    let (mut pc, mut expect) = (0i64, 0i64);
    let mut seen: HashSet<(i64, [i64; 4])> = HashSet::new();
    while pc >= 0 && (pc as usize) < prog.len() {
        let ins = &prog[pc as usize];
        match ins.op.as_str() {
            "cpy" => {
                if let Arg::Reg(r) = ins.b {
                    reg[r] = val(&reg, ins.a);
                }
            }
            "inc" => {
                if let Arg::Reg(r) = ins.a {
                    reg[r] += 1;
                }
            }
            "dec" => {
                if let Arg::Reg(r) = ins.a {
                    reg[r] -= 1;
                }
            }
            "jnz" => {
                if val(&reg, ins.a) != 0 {
                    pc += val(&reg, ins.b);
                    continue;
                }
            }
            "out" => {
                if val(&reg, ins.a) != expect {
                    return false;
                }
                expect ^= 1;
                if !seen.insert((pc, reg)) {
                    return true; // same state again: the pattern repeats forever
                }
            }
            _ => {}
        }
        pc += 1;
    }
    false
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let prog: Vec<Ins> = data
        .trim()
        .lines()
        .map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            Ins {
                op: f[0].to_string(),
                a: parse_arg(f[1]),
                b: if f.len() > 2 { parse_arg(f[2]) } else { Arg::Imm(0) },
            }
        })
        .collect();
    let mut a = 1;
    while !signal_ok(&prog, a) {
        a += 1;
    }
    println!("{}", a);
    println!("*");
}
