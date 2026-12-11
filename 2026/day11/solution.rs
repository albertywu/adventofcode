//! Every instruction maps acc -> sign*acc + offset, optionally only when acc < Y or acc > Y.
//! Part 1: run the program on 2026.
//! Part 2: count every start value that ends at 2026. Work backwards from the set {2026},
//! kept as sorted, merged integer intervals: the values an instruction sends into S are the
//! condition-true values whose image lands in S, plus the condition-false values already in
//! S. Each step is a bijection or an intersection, so the intervals stay finite.
use std::env;
use std::fs;

const ITEM: i64 = 2026;

struct Ins {
    sign: i64,
    off: i64,
    op: Option<char>,
    y: i64,
}

fn parse(path: &str) -> Vec<Ins> {
    let text = fs::read_to_string(path).expect("read input");
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            // "acc = acc + X [if acc < Y]" or "acc = X - acc [if acc > Y]"
            let w: Vec<&str> = l.split_whitespace().collect();
            let (sign, off, rest) = if w[2] == "acc" {
                (1, w[4].parse().unwrap(), &w[5..])
            } else {
                (-1, w[2].parse().unwrap(), &w[5..])
            };
            match rest {
                [] => Ins { sign, off, op: None, y: 0 },
                ["if", "acc", op, y] => Ins { sign, off, op: op.chars().next(), y: y.parse().unwrap() },
                _ => panic!("bad line: {}", l),
            }
        })
        .collect()
}

impl Ins {
    fn applies(&self, acc: i64) -> bool {
        match self.op {
            None => true,
            Some('<') => acc < self.y,
            _ => acc > self.y,
        }
    }

    /// [lo, hi] intersected with the values where the condition is `want`.
    fn clip(&self, mut lo: i64, mut hi: i64, want: bool) -> Option<(i64, i64)> {
        match self.op {
            None => return if want { Some((lo, hi)) } else { None },
            Some(op) => {
                if (op == '<') == want {
                    hi = hi.min(if op == '<' { self.y - 1 } else { self.y });
                } else {
                    lo = lo.max(if op == '>' { self.y + 1 } else { self.y });
                }
            }
        }
        if lo <= hi { Some((lo, hi)) } else { None }
    }
}

fn run(prog: &[Ins], mut acc: i64) -> i64 {
    for ins in prog {
        if ins.applies(acc) {
            acc = ins.sign * acc + ins.off;
        }
    }
    acc
}

fn merge(mut ivs: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    ivs.sort();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (lo, hi) in ivs {
        match out.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

fn preimages(prog: &[Ins], target: i64) -> Vec<(i64, i64)> {
    let mut s = vec![(target, target)];
    for ins in prog.iter().rev() {
        let mut nxt = Vec::new();
        for &(lo, hi) in &s {
            let (a, b) = ((lo - ins.off) * ins.sign, (hi - ins.off) * ins.sign); // values mapped into [lo, hi]
            nxt.extend(ins.clip(a.min(b), a.max(b), true));
            nxt.extend(ins.clip(lo, hi, false));
        }
        s = merge(nxt);
    }
    s
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let prog = parse(args.get(1).map(String::as_str).unwrap_or("input.txt"));
    println!("{}", run(&prog, ITEM));
    println!("{}", preimages(&prog, ITEM).iter().map(|(lo, hi)| hi - lo + 1).sum::<i64>());
}
