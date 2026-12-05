// Day 12: tiny recursive-descent JSON scanner returning (sum of all numbers, sum ignoring objects with a "red" value).
use std::fs;

struct P<'a> {
    b: &'a [u8],
    i: usize,
}

struct Val {
    all: i64,
    nored: i64,
    is_red: bool,
}

impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn string(&mut self) -> String {
        self.i += 1; // opening quote
        let start = self.i;
        while self.b[self.i] != b'"' {
            if self.b[self.i] == b'\\' {
                self.i += 1;
            }
            self.i += 1;
        }
        let s = String::from_utf8_lossy(&self.b[start..self.i]).to_string();
        self.i += 1;
        s
    }

    fn value(&mut self) -> Val {
        self.ws();
        let mut v = Val { all: 0, nored: 0, is_red: false };
        match self.b[self.i] {
            b'"' => v.is_red = self.string() == "red",
            b'[' | b'{' => {
                let (open, close) = if self.b[self.i] == b'[' { (b'[', b']') } else { (b'{', b'}') };
                let mut red = false;
                self.i += 1;
                loop {
                    self.ws();
                    if self.b[self.i] == close {
                        self.i += 1;
                        break;
                    }
                    if self.b[self.i] == b',' {
                        self.i += 1;
                        continue;
                    }
                    if open == b'{' {
                        self.string(); // key
                        self.ws();
                        self.i += 1; // colon
                    }
                    let e = self.value();
                    v.all += e.all;
                    v.nored += e.nored;
                    red |= e.is_red;
                }
                if open == b'{' && red {
                    v.nored = 0;
                }
            }
            _ => {
                let start = self.i;
                while self.i < self.b.len() && (self.b[self.i] == b'-' || self.b[self.i].is_ascii_digit()) {
                    self.i += 1;
                }
                let n: i64 = std::str::from_utf8(&self.b[start..self.i]).unwrap().parse().unwrap();
                v.all = n;
                v.nored = n;
            }
        }
        v
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut p = P { b: text.as_bytes(), i: 0 };
    let v = p.value();
    println!("{}", v.all);
    println!("{}", v.nored);
}
