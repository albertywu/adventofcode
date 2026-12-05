// Intersect ingredient sets per allergen; part 1 counts uses of non-candidates, part 2 resolves allergens by elimination.
use std::collections::{BTreeMap, HashSet};
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let mut foods: Vec<Vec<&str>> = vec![];
    let mut cand: BTreeMap<&str, HashSet<&str>> = BTreeMap::new();
    for l in data.trim().lines() {
        let (ing, al) = l.trim_end_matches(')').split_once(" (contains ").unwrap();
        let ing: Vec<&str> = ing.split(' ').collect();
        let set: HashSet<&str> = ing.iter().cloned().collect();
        for a in al.split(", ") {
            match cand.get_mut(a) {
                Some(old) => old.retain(|i| set.contains(i)),
                None => {
                    cand.insert(a, set.clone());
                }
            }
        }
        foods.push(ing);
    }
    let risky: HashSet<&str> = cand.values().flatten().cloned().collect();
    println!("{}", foods.iter().flatten().filter(|i| !risky.contains(*i)).count());
    let mut res: BTreeMap<&str, &str> = BTreeMap::new();
    while !cand.is_empty() {
        let a = *cand.iter().find(|(_, s)| s.len() == 1).unwrap().0;
        let ing = *cand.remove(a).unwrap().iter().next().unwrap();
        res.insert(a, ing);
        for s in cand.values_mut() {
            s.remove(ing);
        }
    }
    println!("{}", res.values().cloned().collect::<Vec<_>>().join(","));
}
