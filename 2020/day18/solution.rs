// Recursive-descent evaluator; part 1: + and * share precedence, part 2: + binds tighter than *.
use std::fs;

struct Parser {
    toks: Vec<String>,
    pos: usize,
    adv: bool,
}

impl Parser {
    fn peek(&self) -> Option<&str> {
        self.toks.get(self.pos).map(|s| s.as_str())
    }
    fn atom(&mut self) -> u64 {
        let t = self.toks[self.pos].clone();
        self.pos += 1;
        if t == "(" {
            let v = if self.adv { self.mul() } else { self.flat() };
            self.pos += 1;
            return v;
        }
        t.parse().unwrap()
    }
    fn flat(&mut self) -> u64 {
        let mut v = self.atom();
        while let Some(op @ ("+" | "*")) = self.peek() {
            let plus = op == "+";
            self.pos += 1;
            let r = self.atom();
            v = if plus { v + r } else { v * r };
        }
        v
    }
    fn add(&mut self) -> u64 {
        let mut v = self.atom();
        while self.peek() == Some("+") {
            self.pos += 1;
            v += self.atom();
        }
        v
    }
    fn mul(&mut self) -> u64 {
        let mut v = self.add();
        while self.peek() == Some("*") {
            self.pos += 1;
            v *= self.add();
        }
        v
    }
}

fn evaluate(s: &str, adv: bool) -> u64 {
    let spaced = s.replace('(', "( ").replace(')', " )");
    let mut p = Parser { toks: spaced.split_whitespace().map(String::from).collect(), pos: 0, adv };
    if adv { p.mul() } else { p.flat() }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let (mut a, mut b) = (0, 0);
    for l in data.lines().filter(|l| !l.is_empty()) {
        a += evaluate(l, false);
        b += evaluate(l, true);
    }
    println!("{}\n{}", a, b);
}
