// Day 15: BFS over the maze, cloning the Intcode VM per frontier cell; part 2 floods from the oxygen system.
use std::collections::{HashMap, HashSet};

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

const DIRS: [(i64, i32, i32); 4] = [(1, 0, -1), (2, 0, 1), (3, -1, 0), (4, 1, 0)];

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<i64> = text.trim().split(',').map(|s| s.parse().unwrap()).collect();
    let mut dist: HashMap<(i32, i32), i32> = HashMap::new();
    let mut open: HashSet<(i32, i32)> = HashSet::new();
    dist.insert((0, 0), 0);
    open.insert((0, 0));
    let mut oxygen = (0, 0);
    let mut queue = vec![((0, 0), VM::new(&prog))];
    let mut h = 0;
    while h < queue.len() {
        let (p, vm) = (queue[h].0, queue[h].1.clone());
        h += 1;
        for &(cmd, dx, dy) in &DIRS {
            let np = (p.0 + dx, p.1 + dy);
            if dist.contains_key(&np) { continue; }
            let mut v = vm.clone();
            v.inp.push_back(cmd);
            v.out.clear();
            v.run();
            let r = v.out[0];
            if r == 0 { dist.insert(np, -1); continue; }
            dist.insert(np, dist[&p] + 1);
            open.insert(np);
            if r == 2 { oxygen = np; }
            queue.push((np, v));
        }
    }
    println!("{}", dist[&oxygen]);

    let mut seen: HashMap<(i32, i32), i32> = HashMap::new();
    seen.insert(oxygen, 0);
    let mut q = vec![oxygen];
    let mut best = 0;
    let mut h = 0;
    while h < q.len() {
        let p = q[h];
        h += 1;
        best = best.max(seen[&p]);
        for &(_, dx, dy) in &DIRS {
            let n = (p.0 + dx, p.1 + dy);
            if open.contains(&n) && !seen.contains_key(&n) {
                seen.insert(n, seen[&p] + 1);
                q.push(n);
            }
        }
    }
    println!("{}", best);
}
