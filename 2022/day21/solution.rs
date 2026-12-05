// Day 21: evaluate the monkey expression tree; for part 2 find the branch of root that depends on "humn" and invert
// each operation on the way down to solve for humn.
use std::collections::HashMap;
use std::fs;

enum M {
    Num(i64),
    Op(String, char, String),
}

fn ev(ms: &HashMap<String, M>, n: &str) -> i64 {
    match &ms[n] {
        M::Num(v) => *v,
        M::Op(l, op, r) => {
            let (a, b) = (ev(ms, l), ev(ms, r));
            match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                _ => a / b,
            }
        }
    }
}

fn has_humn(ms: &HashMap<String, M>, n: &str) -> bool {
    if n == "humn" {
        return true;
    }
    match &ms[n] {
        M::Num(_) => false,
        M::Op(l, _, r) => has_humn(ms, l) || has_humn(ms, r),
    }
}

fn solve(ms: &HashMap<String, M>, n: &str, target: i64) -> i64 {
    if n == "humn" {
        return target;
    }
    let M::Op(l, op, r) = &ms[n] else { panic!("leaf") };
    if has_humn(ms, l) {
        let v = ev(ms, r);
        let want = match op {
            '+' => target - v,
            '-' => target + v,
            '*' => target / v,
            _ => target * v,
        };
        solve(ms, l, want)
    } else {
        let v = ev(ms, l);
        let want = match op {
            '+' => target - v,
            '-' => v - target,
            '*' => target / v,
            _ => v / target,
        };
        solve(ms, r, want)
    }
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(p).unwrap();
    let mut ms: HashMap<String, M> = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (name, expr) = line.trim().split_once(": ").unwrap();
        let t: Vec<&str> = expr.split_whitespace().collect();
        let m = if t.len() == 1 {
            M::Num(t[0].parse().unwrap())
        } else {
            M::Op(t[0].to_string(), t[1].chars().next().unwrap(), t[2].to_string())
        };
        ms.insert(name.to_string(), m);
    }
    println!("{}", ev(&ms, "root"));
    let M::Op(l, _, r) = &ms["root"] else { panic!("root") };
    if has_humn(&ms, l) {
        println!("{}", solve(&ms, l, ev(&ms, r)));
    } else {
        println!("{}", solve(&ms, r, ev(&ms, l)));
    }
}
