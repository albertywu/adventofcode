// Day 7: bag containment graph; part 1 counts ancestors of "shiny gold", part 2 counts bags inside it (memoised DFS).
use std::collections::HashMap;
use std::env;
use std::fs;

type Rules<'a> = HashMap<&'a str, Vec<(u64, &'a str)>>;

fn holds_gold<'a>(c: &'a str, rules: &Rules<'a>, memo: &mut HashMap<&'a str, bool>) -> bool {
    if let Some(&v) = memo.get(c) {
        return v;
    }
    let mut r = false;
    for &(_, k) in &rules[c] {
        if k == "shiny gold" || holds_gold(k, rules, memo) {
            r = true;
            break;
        }
    }
    memo.insert(c, r);
    r
}

fn inside<'a>(c: &'a str, rules: &Rules<'a>, memo: &mut HashMap<&'a str, u64>) -> u64 {
    if let Some(&v) = memo.get(c) {
        return v;
    }
    let mut s = 0;
    for &(n, k) in &rules[c] {
        s += n * (1 + inside(k, rules, memo));
    }
    memo.insert(c, s);
    s
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut rules: Rules = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (outer, rest) = line.split_once(" bags contain ").unwrap();
        let mut v = Vec::new();
        if !rest.starts_with("no other") {
            for part in rest.trim_end_matches('.').split(", ") {
                let (n, name) = part.split_once(' ').unwrap();
                let name = name.rsplit_once(' ').unwrap().0; // drop trailing "bag(s)"
                v.push((n.parse().unwrap(), name));
            }
        }
        rules.insert(outer, v);
    }
    let mut gm = HashMap::new();
    let p1 = rules.keys().filter(|&&c| holds_gold(c, &rules, &mut gm)).count();
    println!("{}", p1);
    println!("{}", inside("shiny gold", &rules, &mut HashMap::new()));
}
