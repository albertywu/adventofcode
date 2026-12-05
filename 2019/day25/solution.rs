// Day 25: text adventure on Intcode. DFS-explore the ship picking up every safe item, walk to the Security
// Checkpoint, then try item subsets (Gray-code order, one drop/take per step) until the floor lets us through.
use std::collections::BTreeSet;
use std::collections::HashSet;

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

const BAD: [&str; 5] = ["infinite loop", "giant electromagnet", "molten lava", "escape pod", "photons"];

fn opposite(d: &str) -> &'static str {
    match d {
        "north" => "south",
        "south" => "north",
        "east" => "west",
        _ => "east",
    }
}

struct Game {
    vm: VM,
    inventory: BTreeSet<String>,
    visited: HashSet<String>,
    checkpoint: Vec<String>,
    exit_dir: String,
}

fn parse(text: &str) -> (String, Vec<String>, Vec<String>) {
    let (mut name, mut doors, mut items, mut mode) = (String::new(), Vec::new(), Vec::new(), 0);
    for line in text.split('\n') {
        if line.starts_with("== ") && line.ends_with(" ==") {
            name = line[3..line.len() - 3].to_string();
            doors.clear();
            items.clear();
            mode = 0;
        } else if line == "Doors here lead:" {
            mode = 1;
        } else if line == "Items here:" {
            mode = 2;
        } else if line.is_empty() {
            mode = 0;
        } else if let Some(rest) = line.strip_prefix("- ") {
            if mode == 1 { doors.push(rest.to_string()) } else if mode == 2 { items.push(rest.to_string()) }
        }
    }
    (name, doors, items)
}

impl Game {
    fn run(&mut self) -> String {
        self.vm.run();
        let text: String = self.vm.out.iter().map(|&c| c as u8 as char).collect();
        self.vm.out.clear();
        text
    }
    fn send(&mut self, cmd: &str) -> String {
        for c in cmd.bytes().chain(std::iter::once(b'\n')) {
            self.vm.inp.push_back(c as i64);
        }
        self.run()
    }
    fn explore(&mut self, text: &str, path: &[String], came_from: &str) {
        let (name, doors, items) = parse(text);
        self.visited.insert(name.clone());
        if name == "Security Checkpoint" {
            self.checkpoint = path.to_vec();
            self.exit_dir = doors.iter().find(|d| d.as_str() != came_from).unwrap().clone();
            return;
        }
        for it in items {
            if !BAD.contains(&it.as_str()) {
                self.send(&format!("take {}", it));
                self.inventory.insert(it);
            }
        }
        for d in doors {
            if d == came_from {
                continue;
            }
            let nxt = self.send(&d);
            let next_name = parse(&nxt).0;
            if !self.visited.contains(&next_name) || next_name == "Security Checkpoint" {
                let mut p = path.to_vec();
                p.push(d.clone());
                self.explore(&nxt, &p, opposite(&d));
            }
            self.send(opposite(&d));
        }
    }
}

fn find_code(out: &str) -> Option<String> {
    let k = out.find("typing ")? + "typing ".len();
    let digits: String = out[k..].chars().take_while(|c| c.is_ascii_digit()).collect();
    if !digits.is_empty() && out[k + digits.len()..].starts_with(" on the keypad") { Some(digits) } else { None }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<i64> = text.trim().split(',').map(|s| s.parse().unwrap()).collect();
    let mut g = Game { vm: VM::new(&prog), inventory: BTreeSet::new(), visited: HashSet::new(), checkpoint: Vec::new(), exit_dir: String::new() };
    let first = g.run();
    g.explore(&first, &[], "");
    for d in g.checkpoint.clone() {
        g.send(&d);
    }

    let items: Vec<String> = g.inventory.iter().cloned().collect();
    let mut held: HashSet<String> = items.iter().cloned().collect();
    let mut code = None;
    let exit_dir = g.exit_dir.clone();
    for i in 0..1usize << items.len() {
        let gray = i ^ (i >> 1);
        let want: HashSet<String> = items.iter().enumerate().filter(|(j, _)| gray >> j & 1 == 1).map(|(_, s)| s.clone()).collect();
        for it in &items {
            if held.contains(it) && !want.contains(it) {
                g.send(&format!("drop {}", it));
            }
        }
        for it in &items {
            if want.contains(it) && !held.contains(it) {
                g.send(&format!("take {}", it));
            }
        }
        held = want;
        let out = g.send(&exit_dir);
        if let Some(c) = find_code(&out) {
            code = Some(c);
            break;
        }
    }
    println!("{}", code.unwrap_or_default());
    println!("*");
}
