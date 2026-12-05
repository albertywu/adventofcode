// Day 19: part 1 runs each part through the workflows; part 2 pushes (x,m,a,s) value ranges through, splitting at each rule.
use std::collections::HashMap;
use std::env;
use std::fs;

struct Rule {
    cat: Option<usize>,
    less: bool,
    val: i64,
    dest: String,
}

type Flows = HashMap<String, Vec<Rule>>;

fn cat_index(c: char) -> usize {
    "xmas".find(c).unwrap()
}

fn accepted(flows: &Flows, part: &[i64; 4]) -> bool {
    let mut cur = "in";
    while cur != "A" && cur != "R" {
        for r in &flows[cur] {
            let ok = match r.cat {
                None => true,
                Some(c) => if r.less { part[c] < r.val } else { part[c] > r.val },
            };
            if ok {
                cur = &r.dest;
                break;
            }
        }
    }
    cur == "A"
}

fn count(flows: &Flows, cur: &str, mut rg: [(i64, i64); 4]) -> i64 {
    if cur == "R" {
        return 0;
    }
    if cur == "A" {
        return rg.iter().map(|&(lo, hi)| hi - lo + 1).product();
    }
    let mut n = 0;
    for r in &flows[cur] {
        let c = match r.cat {
            None => return n + count(flows, &r.dest, rg),
            Some(c) => c,
        };
        let (lo, hi) = rg[c];
        let (yes, no) = if r.less {
            ((lo, hi.min(r.val - 1)), (lo.max(r.val), hi))
        } else {
            ((lo.max(r.val + 1), hi), (lo, hi.min(r.val)))
        };
        if yes.0 <= yes.1 {
            let mut nr = rg;
            nr[c] = yes;
            n += count(flows, &r.dest, nr);
        }
        if no.0 > no.1 {
            return n;
        }
        rg[c] = no;
    }
    n
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (wf, parts) = data.trim().split_once("\n\n").unwrap();
    let mut flows: Flows = HashMap::new();
    for line in wf.lines() {
        let line = line.trim_end_matches('}');
        let (name, rest) = line.split_once('{').unwrap();
        let rules = rest
            .split(',')
            .map(|r| match r.split_once(':') {
                None => Rule { cat: None, less: false, val: 0, dest: r.to_string() },
                Some((cond, dest)) => Rule {
                    cat: Some(cat_index(cond.chars().next().unwrap())),
                    less: cond.as_bytes()[1] == b'<',
                    val: cond[2..].parse().unwrap(),
                    dest: dest.to_string(),
                },
            })
            .collect();
        flows.insert(name.to_string(), rules);
    }
    let mut total = 0;
    for line in parts.lines() {
        let mut part = [0i64; 4];
        for kv in line.trim().trim_matches(|c| c == '{' || c == '}').split(',') {
            part[cat_index(kv.chars().next().unwrap())] = kv[2..].parse().unwrap();
        }
        if accepted(&flows, &part) {
            total += part.iter().sum::<i64>();
        }
    }
    println!("{}\n{}", total, count(&flows, "in", [(1, 4000); 4]));
}
