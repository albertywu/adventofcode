// Day 8: tiny VM (acc/jmp/nop). Part 1: acc at first repeated instruction. Part 2: flip one jmp/nop so it terminates.
use std::env;
use std::fs;

fn run(p: &[(String, i64)]) -> (i64, bool) {
    let (mut acc, mut pc) = (0i64, 0i64);
    let mut seen = vec![false; p.len()];
    while pc >= 0 && (pc as usize) < p.len() && !seen[pc as usize] {
        seen[pc as usize] = true;
        let (op, a) = &p[pc as usize];
        match op.as_str() {
            "acc" => {
                acc += a;
                pc += 1;
            }
            "jmp" => pc += a,
            _ => pc += 1,
        }
    }
    (acc, pc == p.len() as i64)
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let prog: Vec<(String, i64)> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (op, a) = l.split_once(' ').unwrap();
            (op.to_string(), a.parse().unwrap())
        })
        .collect();
    println!("{}", run(&prog).0);
    for i in 0..prog.len() {
        let flipped = match prog[i].0.as_str() {
            "jmp" => "nop",
            "nop" => "jmp",
            _ => continue,
        };
        let mut p = prog.clone();
        p[i].0 = flipped.to_string();
        let (acc, ok) = run(&p);
        if ok {
            println!("{}", acc);
            break;
        }
    }
}
