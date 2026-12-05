// Day 20: simulate pulses. Part 2: rx is fed by one conjunction; each of its inputs goes high on a fixed cycle, so answer = LCM of those first-high press counts.
use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;

struct Net {
    mods: HashMap<String, Vec<String>>,
    kind: HashMap<String, u8>,
    inputs: HashMap<String, Vec<String>>,
}

fn run(net: &Net, presses: u64, watch: &HashSet<String>) -> ([u64; 2], HashMap<String, u64>) {
    let mut state: HashMap<&str, bool> = HashMap::new();
    let mut mem: HashMap<&str, HashMap<&str, bool>> = HashMap::new();
    for (n, &t) in &net.kind {
        if t == b'&' {
            let m = net.inputs[n].iter().map(|i| (i.as_str(), false)).collect();
            mem.insert(n.as_str(), m);
        }
    }
    let mut counts = [0u64; 2];
    let mut first = HashMap::new();
    for press in 1..=presses {
        let mut q: VecDeque<(&str, &str, bool)> = VecDeque::new();
        q.push_back(("button", "broadcaster", false));
        while let Some((src, dst, high)) = q.pop_front() {
            counts[high as usize] += 1;
            if high && watch.contains(src) && !first.contains_key(src) {
                first.insert(src.to_string(), press);
            }
            let out = match net.kind.get(dst) {
                Some(b'b') => high,
                Some(b'%') => {
                    if high {
                        continue;
                    }
                    let s = state.entry(dst).or_insert(false);
                    *s = !*s;
                    *s
                }
                Some(b'&') => {
                    let m = mem.get_mut(dst).unwrap();
                    m.insert(src, high);
                    !m.values().all(|&v| v)
                }
                _ => continue,
            };
            for o in &net.mods[dst] {
                q.push_back((dst, o, out));
            }
        }
    }
    (counts, first)
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut net = Net { mods: HashMap::new(), kind: HashMap::new(), inputs: HashMap::new() };
    for line in data.trim().lines() {
        let (name, outs) = line.split_once(" -> ").unwrap();
        let (t, name) = match name.as_bytes()[0] {
            c @ (b'%' | b'&') => (c, &name[1..]),
            _ => (b'b', name),
        };
        net.mods.insert(name.to_string(), outs.split(", ").map(String::from).collect());
        net.kind.insert(name.to_string(), t);
    }
    for (n, outs) in &net.mods {
        for o in outs {
            net.inputs.entry(o.clone()).or_default().push(n.clone());
        }
    }
    let (c, _) = run(&net, 1000, &HashSet::new());
    println!("{}", c[0] * c[1]);
    let watch: HashSet<String> = net.inputs[&net.inputs["rx"][0]].iter().cloned().collect();
    let (_, first) = run(&net, 100000, &watch);
    let l = first.values().fold(1u64, |l, &v| l / gcd(l, v) * v);
    println!("{}", l);
}
