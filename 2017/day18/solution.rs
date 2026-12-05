// Part 1: run one program until the first non-zero rcv. Part 2: run two programs (p = 0/1) with message queues until both block.
use std::collections::VecDeque;
use std::fs;

struct Ins {
    op: String,
    x: String,
    y: String,
}

struct Prog {
    reg: [i64; 26],
    pc: i64,
    q: VecDeque<i64>,
    sent: usize,
}

impl Prog {
    fn new(pid: i64) -> Prog {
        let mut reg = [0; 26];
        reg[(b'p' - b'a') as usize] = pid;
        Prog { reg, pc: 0, q: VecDeque::new(), sent: 0 }
    }

    fn val(&self, s: &str) -> i64 {
        let b = s.as_bytes()[0];
        if b.is_ascii_lowercase() {
            self.reg[(b - b'a') as usize]
        } else {
            s.parse().unwrap()
        }
    }

    fn set(&mut self, r: &str, v: i64) {
        self.reg[(r.as_bytes()[0] - b'a') as usize] = v;
    }

    // Runs until blocked/terminated; in part-1 mode returns the recovered frequency.
    fn run(&mut self, prog: &[Ins], out: &mut VecDeque<i64>, part1: bool) -> Option<i64> {
        let mut last = None;
        while self.pc >= 0 && (self.pc as usize) < prog.len() {
            let ins = &prog[self.pc as usize];
            match ins.op.as_str() {
                "snd" => {
                    let v = self.val(&ins.x);
                    last = Some(v);
                    out.push_back(v);
                    self.sent += 1;
                }
                "set" => self.set(&ins.x, self.val(&ins.y)),
                "add" => self.set(&ins.x, self.val(&ins.x) + self.val(&ins.y)),
                "mul" => self.set(&ins.x, self.val(&ins.x) * self.val(&ins.y)),
                "mod" => self.set(&ins.x, self.val(&ins.x) % self.val(&ins.y)),
                "rcv" => {
                    if part1 {
                        if self.val(&ins.x) != 0 {
                            return last;
                        }
                    } else if let Some(v) = self.q.pop_front() {
                        self.set(&ins.x, v);
                    } else {
                        return None;
                    }
                }
                "jgz" => {
                    if self.val(&ins.x) > 0 {
                        self.pc += self.val(&ins.y);
                        continue;
                    }
                }
                _ => panic!("bad op"),
            }
            self.pc += 1;
        }
        None
    }
}

fn main() {
    let file = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(file).unwrap();
    let prog: Vec<Ins> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            Ins { op: f[0].to_string(), x: f[1].to_string(), y: f.get(2).unwrap_or(&"0").to_string() }
        })
        .collect();
    let mut sink = VecDeque::new();
    match Prog::new(0).run(&prog, &mut sink, true) {
        Some(v) => println!("{}", v),
        None => println!("None"),
    }
    let mut p0 = Prog::new(0);
    let mut p1 = Prog::new(1);
    loop {
        let (n0, n1) = (p0.sent, p1.sent);
        p0.run(&prog, &mut p1.q, false);
        p1.run(&prog, &mut p0.q, false);
        if p0.sent == n0 && p1.sent == n1 {
            break;
        }
    }
    println!("{}", p1.sent);
}
