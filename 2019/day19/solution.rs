// Day 19: probe the tractor beam with a fresh VM per point. Part 2 walks down the beam's left edge and checks
// whether the square's top-right corner (x+99, y-99) is also inside the beam.
// Intcode VM: run() executes until halt or until input is needed.
use std::collections::VecDeque;

#[derive(Clone)]
struct VM {
    m: Vec<i64>,
    ip: i64,
    rb: i64,
    inp: VecDeque<i64>,
    out: Vec<i64>,
    halted: bool,
}

impl VM {
    fn new(prog: &[i64]) -> VM {
        VM { m: prog.to_vec(), ip: 0, rb: 0, inp: VecDeque::new(), out: Vec::new(), halted: false }
    }
    fn rd(&self, a: i64) -> i64 {
        self.m.get(a as usize).copied().unwrap_or(0)
    }
    fn wr(&mut self, a: i64, x: i64) {
        let a = a as usize;
        if a >= self.m.len() {
            self.m.resize(a + 16, 0);
        }
        self.m[a] = x;
    }
    fn addr(&self, i: i64) -> i64 {
        let mode = self.rd(self.ip) / 10i64.pow(i as u32 + 1) % 10;
        let x = self.rd(self.ip + i);
        match mode {
            0 => x,
            1 => self.ip + i,
            _ => self.rb + x,
        }
    }
    fn arg(&self, i: i64) -> i64 {
        self.rd(self.addr(i))
    }
    fn run(&mut self) {
        loop {
            let op = self.rd(self.ip) % 100;
            match op {
                99 => { self.halted = true; return; }
                1 => { let r = self.arg(1) + self.arg(2); let a = self.addr(3); self.wr(a, r); self.ip += 4; }
                2 => { let r = self.arg(1) * self.arg(2); let a = self.addr(3); self.wr(a, r); self.ip += 4; }
                3 => {
                    let x = match self.inp.pop_front() { Some(x) => x, None => return };
                    let a = self.addr(1);
                    self.wr(a, x);
                    self.ip += 2;
                }
                4 => { let x = self.arg(1); self.out.push(x); self.ip += 2; }
                5 => { self.ip = if self.arg(1) != 0 { self.arg(2) } else { self.ip + 3 }; }
                6 => { self.ip = if self.arg(1) == 0 { self.arg(2) } else { self.ip + 3 }; }
                7 => { let r = (self.arg(1) < self.arg(2)) as i64; let a = self.addr(3); self.wr(a, r); self.ip += 4; }
                8 => { let r = (self.arg(1) == self.arg(2)) as i64; let a = self.addr(3); self.wr(a, r); self.ip += 4; }
                9 => { self.rb += self.arg(1); self.ip += 2; }
                _ => panic!("bad opcode {} at {}", op, self.ip),
            }
        }
    }
}

fn pulled(prog: &[i64], x: i64, y: i64) -> bool {
    let mut vm = VM::new(prog);
    vm.inp.push_back(x);
    vm.inp.push_back(y);
    vm.run();
    vm.out[0] == 1
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<i64> = text.trim().split(',').map(|s| s.parse().unwrap()).collect();
    let mut count = 0;
    for y in 0..50 {
        for x in 0..50 {
            if pulled(&prog, x, y) {
                count += 1;
            }
        }
    }
    println!("{}", count);

    let (mut x, mut y) = (0i64, 100i64);
    loop {
        while !pulled(&prog, x, y) {
            x += 1;
        }
        if pulled(&prog, x + 99, y - 99) {
            println!("{}", x * 10000 + y - 99);
            return;
        }
        y += 1;
    }
}
