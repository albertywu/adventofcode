// Assembunny interpreter with tgl; a peephole fuses the cpy/inc/dec/jnz multiply loop so a=12 runs instantly.
use std::env;
use std::fs;

// Arg is a register index or an immediate value.
#[derive(Clone, Copy, PartialEq)]
enum Arg {
    Reg(usize),
    Imm(i64),
}

#[derive(Clone)]
struct Ins {
    op: String,
    a: Arg,
    b: Arg,
    n: usize, // operand count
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

// cpy X C; inc A; dec C; jnz C -2; dec D; jnz D -5  =>  A += X*D, C = D = 0.
fn fuse(prog: &[Ins], pc: usize, reg: &mut [i64; 4]) -> bool {
    if pc + 6 > prog.len() {
        return false;
    }
    let w = &prog[pc..pc + 6];
    let ops = ["cpy", "inc", "dec", "jnz", "dec", "jnz"];
    if w.iter().zip(ops).any(|(i, o)| i.op != o) {
        return false;
    }
    let (x, c) = (w[0].a, w[0].b);
    let (a, d) = (w[1].a, w[4].a);
    if !(w[2].a == c && w[3].a == c && w[3].b == Arg::Imm(-2) && w[5].a == d && w[5].b == Arg::Imm(-5)) {
        return false;
    }
    if let (Arg::Reg(a), Arg::Reg(c), Arg::Reg(d)) = (a, c, d) {
        if a != c && a != d && c != d && x != Arg::Reg(d) {
            reg[a] += val(reg, x) * reg[d];
            reg[c] = 0;
            reg[d] = 0;
            return true;
        }
    }
    false
}

fn run(src: &[Ins], a0: i64) -> i64 {
    let mut prog = src.to_vec();
    let mut reg = [a0, 0, 0, 0];
    let mut pc: i64 = 0;
    while pc >= 0 && (pc as usize) < prog.len() {
        let p = pc as usize;
        if prog[p].op == "cpy" && fuse(&prog, p, &mut reg) {
            pc += 6;
            continue;
        }
        let (a, b) = (prog[p].a, prog[p].b);
        match prog[p].op.as_str() {
            "cpy" => {
                if let Arg::Reg(r) = b {
                    reg[r] = val(&reg, a);
                }
            }
            "inc" => {
                if let Arg::Reg(r) = a {
                    reg[r] += 1;
                }
            }
            "dec" => {
                if let Arg::Reg(r) = a {
                    reg[r] -= 1;
                }
            }
            "jnz" => {
                if val(&reg, a) != 0 {
                    pc += val(&reg, b);
                    continue;
                }
            }
            "tgl" => {
                let t = pc + val(&reg, a);
                if t >= 0 && (t as usize) < prog.len() {
                    let ins = &mut prog[t as usize];
                    ins.op = match (ins.n, ins.op.as_str()) {
                        (1, "inc") => "dec",
                        (1, _) => "inc",
                        (_, "jnz") => "cpy",
                        _ => "jnz",
                    }
                    .to_string();
                }
            }
            _ => {}
        }
        pc += 1;
    }
    reg[0]
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let src: Vec<Ins> = data
        .trim()
        .lines()
        .map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            Ins {
                op: f[0].to_string(),
                a: parse_arg(f[1]),
                b: if f.len() > 2 { parse_arg(f[2]) } else { Arg::Imm(0) },
                n: f.len() - 1,
            }
        })
        .collect();
    println!("{}", run(&src, 7));
    println!("{}", run(&src, 12));
}
