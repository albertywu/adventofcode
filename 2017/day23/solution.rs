// Part 1: run the coprocessor program and count mul. Part 2: the program counts composites in b, b+step, ..., c;
// run the init prefix with a=1 to get b and c, read the step from the loop's "sub b -N", then count them directly.
use std::fs;

fn val(regs: &[i64; 8], x: &str) -> i64 {
    match x.parse::<i64>() {
        Ok(n) => n,
        Err(_) => regs[(x.as_bytes()[0] - b'a') as usize],
    }
}

fn run(prog: &[Vec<String>], regs: &mut [i64; 8], stop_pc: i64) -> usize {
    let (mut pc, mut muls) = (0i64, 0usize);
    while pc >= 0 && (pc as usize) < prog.len() {
        if pc == stop_pc {
            break;
        }
        let i = &prog[pc as usize];
        let r = (i[1].as_bytes()[0].wrapping_sub(b'a')) as usize;
        match i[0].as_str() {
            "set" => regs[r] = val(regs, &i[2]),
            "sub" => regs[r] -= val(regs, &i[2]),
            "mul" => {
                regs[r] *= val(regs, &i[2]);
                muls += 1;
            }
            "jnz" => {
                if val(regs, &i[1]) != 0 {
                    pc += val(regs, &i[2]);
                    continue;
                }
            }
            _ => {}
        }
        pc += 1;
    }
    muls
}

fn composite(n: i64) -> bool {
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return true;
        }
        d += 1;
    }
    false
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let prog: Vec<Vec<String>> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split_whitespace().map(String::from).collect())
        .collect();
    println!("{}", run(&prog, &mut [0; 8], -1));
    let mut regs = [0i64; 8];
    regs[0] = 1;
    run(&prog, &mut regs, 8); // the outer loop starts at "set f 1"
    let step = -prog[prog.len() - 2][2].parse::<i64>().unwrap();
    let mut count = 0;
    let mut n = regs[1];
    while n <= regs[2] {
        if composite(n) {
            count += 1;
        }
        n += step;
    }
    println!("{}", count);
}
