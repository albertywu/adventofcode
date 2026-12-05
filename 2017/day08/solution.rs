// Interpret the register instructions. Part 1: max register at the end; part 2: max value ever held.
use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut reg: HashMap<String, i64> = HashMap::new();
    let mut peak = 0i64;
    for line in text.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 7 {
            continue;
        }
        let amt: i64 = t[2].parse().unwrap();
        let val: i64 = t[6].parse().unwrap();
        reg.entry(t[0].to_string()).or_insert(0);
        let c = *reg.entry(t[4].to_string()).or_insert(0);
        let ok = match t[5] {
            ">" => c > val,
            "<" => c < val,
            ">=" => c >= val,
            "<=" => c <= val,
            "==" => c == val,
            _ => c != val,
        };
        if ok {
            let r = reg.get_mut(t[0]).unwrap();
            *r += if t[1] == "dec" { -amt } else { amt };
            peak = peak.max(*r);
        }
    }
    println!("{}", reg.values().max().unwrap());
    println!("{}", peak);
}
