// Topological order picking the alphabetically first ready step; part 2 simulates workers with an event clock.
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;

fn ready(deps: &BTreeMap<u8, BTreeSet<u8>>, done: &BTreeSet<u8>, started: &BTreeSet<u8>) -> Vec<u8> {
    deps.iter()
        .filter(|(s, d)| !started.contains(s) && d.is_subset(done))
        .map(|(s, _)| *s)
        .collect()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut deps: BTreeMap<u8, BTreeSet<u8>> = BTreeMap::new();
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() > 7 {
            let (a, b) = (w[1].as_bytes()[0], w[7].as_bytes()[0]);
            deps.entry(b).or_default().insert(a);
            deps.entry(a).or_default();
        }
    }
    let n = deps.len();

    let mut done = BTreeSet::new();
    let mut order = String::new();
    while order.len() < n {
        let s = ready(&deps, &done, &done)[0];
        done.insert(s);
        order.push(s as char);
    }
    println!("{}", order);

    let (workers, base) = if n > 6 { (5, 60) } else { (2, 0) }; // the example uses 2 workers, no base time
    let mut done = BTreeSet::new();
    let mut started = BTreeSet::new();
    let mut running: Vec<(usize, u8)> = Vec::new(); // (finish time, step)
    let mut t = 0;
    while done.len() < n {
        let mut rd = ready(&deps, &done, &started).into_iter();
        while running.len() < workers {
            match rd.next() {
                Some(s) => {
                    started.insert(s);
                    running.push((t + base + (s - b'A') as usize + 1, s));
                }
                None => break,
            }
        }
        running.sort();
        let (ft, s) = running.remove(0);
        t = ft;
        done.insert(s);
    }
    println!("{}", t);
}
