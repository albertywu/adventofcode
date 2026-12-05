// DFS over the cave graph counting paths start->end; big caves repeat, small caves once.
// Part 2 allows a single small cave (not start/end) to be visited twice.
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

fn count<'a>(adj: &HashMap<&'a str, Vec<&'a str>>, node: &'a str, seen: &mut HashSet<&'a str>, twice: bool) -> u64 {
    if node == "end" {
        return 1;
    }
    let mut total = 0;
    for &nxt in &adj[node] {
        if nxt == "start" {
            continue;
        }
        let small = nxt.chars().all(|c| c.is_ascii_lowercase());
        if small && seen.contains(nxt) {
            if twice {
                total += count(adj, nxt, seen, false);
            }
        } else if small {
            seen.insert(nxt);
            total += count(adj, nxt, seen, twice);
            seen.remove(nxt);
        } else {
            total += count(adj, nxt, seen, twice);
        }
    }
    total
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    for l in text.split_whitespace() {
        let (a, b) = l.split_once('-').unwrap();
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }
    let mut seen: HashSet<&str> = HashSet::from(["start"]);
    println!("{}", count(&adj, "start", &mut seen, false));
    println!("{}", count(&adj, "start", &mut seen, true));
}
