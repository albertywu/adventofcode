// Intcode (opcodes 1-9, parameter modes): run with input 1 for part 1 and 5 for part 2; answer is the last output.

use std::collections::VecDeque;

/// Intcode computer: `run` executes until halt or until it needs input that is not queued.
#[derive(Clone)]
struct Intcode {
    mem: Vec<i64>,
    ip: usize,
    rel: i64,
    inputs: VecDeque<i64>,
    outputs: Vec<i64>,
    halted: bool,
}

impl Intcode {
    fn new(prog: &[i64]) -> Self {
        Intcode { mem: prog.to_vec(), ip: 0, rel: 0, inputs: VecDeque::new(), outputs: vec![], halted: false }
    }

    /// Address of the n-th parameter (1-based) of the current instruction.
    fn addr(&mut self, n: usize) -> usize {
        let mode = self.mem[self.ip] / 10i64.pow(n as u32 + 1) % 10;
        let p = self.ip + n;
        let a = match mode {
            0 => self.mem[p] as usize,
            1 => p,
            _ => (self.mem[p] + self.rel) as usize,
        };
        if a >= self.mem.len() {
            self.mem.resize(a + 1, 0);
        }
        a
    }

    fn run(&mut self) {
        loop {
            let op = self.mem[self.ip] % 100;
            match op {
                99 => {
                    self.halted = true;
                    return;
                }
                1 | 2 | 7 | 8 => {
                    let (a, b, c) = (self.addr(1), self.addr(2), self.addr(3));
                    let (x, y) = (self.mem[a], self.mem[b]);
                    self.mem[c] = match op {
                        1 => x + y,
                        2 => x * y,
                        7 => (x < y) as i64,
                        _ => (x == y) as i64,
                    };
                    self.ip += 4;
                }
                3 => {
                    let Some(v) = self.inputs.pop_front() else { return };
                    let a = self.addr(1);
                    self.mem[a] = v;
                    self.ip += 2;
                }
                4 => {
                    let a = self.addr(1);
                    self.outputs.push(self.mem[a]);
                    self.ip += 2;
                }
                5 | 6 => {
                    let (a, b) = (self.addr(1), self.addr(2));
                    if (self.mem[a] != 0) == (op == 5) {
                        self.ip = self.mem[b] as usize;
                    } else {
                        self.ip += 3;
                    }
                }
                9 => {
                    let a = self.addr(1);
                    self.rel += self.mem[a];
                    self.ip += 2;
                }
                _ => panic!("bad opcode {} at {}", op, self.ip),
            }
        }
    }
}

fn diagnostic(prog: &[i64], id: i64) -> i64 {
    let mut c = Intcode::new(prog);
    c.inputs.push_back(id);
    c.run();
    let (last, rest) = c.outputs.split_last().unwrap();
    assert!(rest.iter().all(|&v| v == 0), "test failed {:?}", c.outputs);
    *last
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<i64> = text.trim().split(',').map(|s| s.parse().unwrap()).collect();
    println!("{}", diagnostic(&prog, 1));
    println!("{}", diagnostic(&prog, 5));
}
