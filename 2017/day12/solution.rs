// Pipes: connected components via DFS. p1 = size of component of program 0, p2 = number of components.
use std::collections::{HashMap, HashSet};

fn comp(g: &HashMap<usize, Vec<usize>>, seen: &mut HashSet<usize>, s: usize) -> usize {
    let mut st = vec![s];
    seen.insert(s);
    let mut n = 0;
    while let Some(x) = st.pop() {
        n += 1;
        for &y in &g[&x] {
            if seen.insert(y) {
                st.push(y);
            }
        }
    }
    n
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let mut g: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in data.lines() {
        let nums: Vec<usize> = line
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        if !nums.is_empty() {
            g.insert(nums[0], nums[1..].to_vec());
        }
    }
    let mut seen = HashSet::new();
    println!("{}", comp(&g, &mut seen, 0));
    let mut groups = 1;
    for &k in g.keys() {
        if !seen.contains(&k) {
            comp(&g, &mut seen, k);
            groups += 1;
        }
    }
    println!("{}", groups);
}
