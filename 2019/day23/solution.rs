// Day 23: 50 Intcode NICs stepped round-robin (-1 when a NIC has no input). Packets to 255 go to the NAT;
// when a whole round has no traffic the network is idle and the NAT resends its last packet to address 0.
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

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<i64> = text.trim().split(',').map(|s| s.parse().unwrap()).collect();
    let mut nics: Vec<VM> = (0..50)
        .map(|i| {
            let mut v = VM::new(&prog);
            v.inp.push_back(i);
            v
        })
        .collect();
    let mut nat: Option<(i64, i64)> = None;
    let mut first_printed = false;
    let mut last_sent: Option<i64> = None;
    loop {
        let mut active = false;
        for i in 0..nics.len() {
            let had_input = !nics[i].inp.is_empty();
            if !had_input {
                nics[i].inp.push_back(-1);
            }
            nics[i].run();
            if had_input || !nics[i].out.is_empty() {
                active = true;
            }
            let out = std::mem::take(&mut nics[i].out);
            for c in out.chunks(3) {
                let (dest, x, y) = (c[0], c[1], c[2]);
                if dest == 255 {
                    nat = Some((x, y));
                    if !first_printed {
                        first_printed = true;
                        println!("{}", y);
                    }
                } else {
                    nics[dest as usize].inp.push_back(x);
                    nics[dest as usize].inp.push_back(y);
                }
            }
        }
        if !active {
            if let Some((x, y)) = nat {
                if last_sent == Some(y) {
                    println!("{}", y);
                    return;
                }
                last_sent = Some(y);
                nics[0].inp.push_back(x);
                nics[0].inp.push_back(y);
            }
        }
    }
}
