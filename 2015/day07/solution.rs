// Day 7: memoized recursive evaluation of the wire graph; part 2 overrides wire b with part 1's a.
use std::collections::HashMap;
use std::fs;

fn val(x: &str, rules: &HashMap<String, Vec<String>>, cache: &mut HashMap<String, u16>) -> u16 {
    if let Ok(n) = x.parse::<u16>() {
        return n;
    }
    if let Some(&v) = cache.get(x) {
        return v;
    }
    let t = &rules[x];
    let r = match t.len() {
        1 => val(&t[0], rules, cache),
        2 => !val(&t[1], rules, cache),
        _ => {
            let a = val(&t[0], rules, cache);
            let b = val(&t[2], rules, cache);
            match t[1].as_str() {
                "AND" => a & b,
                "OR" => a | b,
                "LSHIFT" => a << b,
                _ => a >> b,
            }
        }
    };
    cache.insert(x.to_string(), r);
    r
}

fn solve(rules: &HashMap<String, Vec<String>>, b_override: Option<u16>) -> u16 {
    let mut cache = HashMap::new();
    if let Some(b) = b_override {
        cache.insert("b".to_string(), b);
    }
    val("a", rules, &mut cache)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut rules = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (expr, out) = line.trim().split_once(" -> ").unwrap();
        rules.insert(out.to_string(), expr.split_whitespace().map(String::from).collect());
    }
    let a = solve(&rules, None);
    println!("{}", a);
    println!("{}", solve(&rules, Some(a)));
}
