// Straightforward interpreter for the two-register machine; part 2 starts with a=1. Prints register b.
use std::env;
use std::fs;

fn run(prog: &[Vec<String>], a: u64) -> u64 {
    let mut r = [a, 0u64];
    let idx = |s: &str| if s == "a" { 0 } else { 1 };
    let mut pc: i64 = 0;
    while pc >= 0 && (pc as usize) < prog.len() {
        let p = &prog[pc as usize];
        let mut off: i64 = 1;
        match p[0].as_str() {
            "hlf" => r[idx(&p[1])] /= 2,
            "tpl" => r[idx(&p[1])] *= 3,
            "inc" => r[idx(&p[1])] += 1,
            "jmp" => off = p[1].parse().unwrap(),
            "jie" => {
                if r[idx(&p[1])] % 2 == 0 {
                    off = p[2].parse().unwrap();
                }
            }
            "jio" => {
                if r[idx(&p[1])] == 1 {
                    off = p[2].parse().unwrap();
                }
            }
            _ => panic!("bad op"),
        }
        pc += off;
    }
    r[1]
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let prog: Vec<Vec<String>> = text
        .trim()
        .lines()
        .map(|l| l.replace(',', "").split_whitespace().map(String::from).collect())
        .collect();
    println!("{}", run(&prog, 0));
    println!("{}", run(&prog, 1));
}
