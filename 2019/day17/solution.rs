// Day 17: read the camera view for intersections; trace the scaffold path as L/R/n tokens, split it into
// main + A/B/C routines (<= 20 chars each) by DFS, and feed them to the robot (memory[0] = 2).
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

struct Grid(Vec<Vec<u8>>);

impl Grid {
    fn at(&self, x: i64, y: i64) -> u8 {
        if y >= 0 && (y as usize) < self.0.len() && x >= 0 && (x as usize) < self.0[y as usize].len() {
            self.0[y as usize][x as usize]
        } else {
            b'.'
        }
    }
}

fn compress(tokens: &[String], i: usize, funcs: &mut Vec<Vec<String>>, seq: &mut String) -> bool {
    if i == tokens.len() {
        return true;
    }
    if seq.len() >= 10 {
        return false;
    }
    for k in 0..funcs.len() {
        let f = funcs[k].clone();
        if tokens[i..].starts_with(&f) {
            seq.push(b"ABC"[k] as char);
            if compress(tokens, i + f.len(), funcs, seq) {
                return true;
            }
            seq.pop();
        }
    }
    if funcs.len() < 3 {
        for n in 1..=tokens.len() - i {
            let f = tokens[i..i + n].to_vec();
            if f.join(",").len() > 20 {
                break;
            }
            funcs.push(f);
            seq.push(b"ABC"[funcs.len() - 1] as char);
            if compress(tokens, i + n, funcs, seq) {
                return true;
            }
            seq.pop();
            funcs.pop();
        }
    }
    false
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<i64> = text.trim().split(',').map(|s| s.parse().unwrap()).collect();
    let mut vm = VM::new(&prog);
    vm.run();
    let view: String = vm.out.iter().map(|&c| c as u8 as char).collect();
    let g = Grid(view.trim().lines().map(|l| l.bytes().collect()).collect());

    let (mut x, mut y, mut dx, mut dy) = (0i64, 0i64, 0i64, 0i64);
    let mut sum = 0;
    for j in 0..g.0.len() as i64 {
        for i in 0..g.0[j as usize].len() as i64 {
            if g.at(i, j) == b'#' && g.at(i + 1, j) == b'#' && g.at(i - 1, j) == b'#' && g.at(i, j + 1) == b'#' && g.at(i, j - 1) == b'#' {
                sum += i * j;
            }
            match g.at(i, j) {
                b'^' => { x = i; y = j; dx = 0; dy = -1; }
                b'v' => { x = i; y = j; dx = 0; dy = 1; }
                b'<' => { x = i; y = j; dx = -1; dy = 0; }
                b'>' => { x = i; y = j; dx = 1; dy = 0; }
                _ => {}
            }
        }
    }
    println!("{}", sum);

    let mut tokens: Vec<String> = Vec::new();
    loop {
        let (turn, ndx, ndy) = if g.at(x + dy, y - dx) == b'#' {
            ("L", dy, -dx)
        } else if g.at(x - dy, y + dx) == b'#' {
            ("R", -dy, dx)
        } else {
            break;
        };
        dx = ndx;
        dy = ndy;
        let mut n = 0;
        while g.at(x + dx, y + dy) == b'#' {
            x += dx;
            y += dy;
            n += 1;
        }
        tokens.push(turn.to_string());
        tokens.push(n.to_string());
    }

    let mut funcs = Vec::new();
    let mut seq = String::new();
    assert!(compress(&tokens, 0, &mut funcs, &mut seq));
    let mut lines = vec![seq.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(",")];
    lines.extend(funcs.iter().map(|f| f.join(",")));
    lines.push("n".to_string());
    let mut vm = VM::new(&prog);
    vm.m[0] = 2;
    for c in (lines.join("\n") + "\n").bytes() {
        vm.inp.push_back(c as i64);
    }
    vm.run();
    println!("{}", vm.out.last().unwrap());
}
