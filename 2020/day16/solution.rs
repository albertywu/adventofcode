// Part 1: sum values valid for no rule. Part 2: per-column candidate rules, resolved by repeated elimination.
use std::fs;

struct Rule {
    name: String,
    r: [u64; 4],
}

impl Rule {
    fn ok(&self, v: u64) -> bool {
        (self.r[0] <= v && v <= self.r[1]) || (self.r[2] <= v && v <= self.r[3])
    }
}

fn nums(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let sec: Vec<&str> = data.trim().split("\n\n").collect();
    let rules: Vec<Rule> = sec[0]
        .lines()
        .map(|l| {
            let (name, rest) = l.split_once(": ").unwrap();
            let n = nums(rest);
            Rule { name: name.to_string(), r: [n[0], n[1], n[2], n[3]] }
        })
        .collect();
    let mine = nums(sec[1].lines().nth(1).unwrap());
    let mut valid: Vec<Vec<u64>> = vec![];
    let mut err = 0;
    for l in sec[2].lines().skip(1) {
        let t = nums(l);
        let mut good = true;
        for &v in &t {
            if !rules.iter().any(|r| r.ok(v)) {
                err += v;
                good = false;
            }
        }
        if good {
            valid.push(t);
        }
    }
    println!("{}", err);
    let n = rules.len();
    let mut cand: Vec<Vec<bool>> =
        (0..n).map(|c| rules.iter().map(|r| valid.iter().all(|t| r.ok(t[c]))).collect()).collect();
    let mut assigned = vec![usize::MAX; n];
    for _ in 0..n {
        for c in 0..n {
            let opts: Vec<usize> = (0..n).filter(|&i| cand[c][i]).collect();
            if opts.len() == 1 && assigned[c] == usize::MAX {
                let r = opts[0];
                assigned[c] = r;
                for o in 0..n {
                    if o != c {
                        cand[o][r] = false;
                    }
                }
                break;
            }
        }
    }
    let mut prod = 1u64;
    for c in 0..n {
        if rules[assigned[c]].name.starts_with("departure") {
            prod *= mine[c];
        }
    }
    println!("{}", prod);
}
