// Monkey business: simulate item throwing. p1: 20 rounds with worry // 3; p2: 10000 rounds, worry kept mod the product of all divisors.
use std::env;
use std::fs;

struct Monkey {
    items: Vec<u64>,
    op: char,
    arg: Option<u64>, // None means "old"
    div: u64,
    to_true: usize,
    to_false: usize,
}

fn nums(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect()
}

fn run(monkeys: &[Monkey], modulus: u64, rounds: usize, relief: bool) -> u64 {
    let mut items: Vec<Vec<u64>> = monkeys.iter().map(|m| m.items.clone()).collect();
    let mut count = vec![0u64; monkeys.len()];
    for _ in 0..rounds {
        for (i, m) in monkeys.iter().enumerate() {
            let cur = std::mem::take(&mut items[i]);
            count[i] += cur.len() as u64;
            for mut w in cur {
                let v = m.arg.unwrap_or(w);
                w = if m.op == '*' { w * v } else { w + v };
                w = if relief { w / 3 } else { w % modulus };
                let to = if w % m.div == 0 { m.to_true } else { m.to_false };
                items[to].push(w);
            }
        }
    }
    count.sort_unstable_by(|a, b| b.cmp(a));
    count[0] * count[1]
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut monkeys = vec![];
    let mut modulus = 1;
    for block in data.trim().split("\n\n") {
        let lines: Vec<&str> = block.lines().collect();
        let f: Vec<&str> = lines[2].split('=').nth(1).unwrap().split_whitespace().collect();
        let m = Monkey {
            items: nums(lines[1]),
            op: f[1].chars().next().unwrap(),
            arg: f[2].parse().ok(),
            div: nums(lines[3])[0],
            to_true: nums(lines[4])[0] as usize,
            to_false: nums(lines[5])[0] as usize,
        };
        modulus *= m.div;
        monkeys.push(m);
    }
    println!("{}", run(&monkeys, modulus, 20, true));
    println!("{}", run(&monkeys, modulus, 10000, false));
}
