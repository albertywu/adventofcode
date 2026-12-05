// Matcher returning the set of reachable end positions per rule (handles the recursive part-2 rules 8 and 11).
use std::collections::{BTreeSet, HashMap};
use std::fs;

enum Rule {
    Lit(u8),
    Alts(Vec<Vec<usize>>),
}

fn ends(rules: &HashMap<usize, Rule>, s: &[u8], r: usize, pos: usize) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    match &rules[&r] {
        Rule::Lit(c) => {
            if pos < s.len() && s[pos] == *c {
                out.insert(pos + 1);
            }
        }
        Rule::Alts(alts) => {
            for alt in alts {
                let mut cur: BTreeSet<usize> = BTreeSet::from([pos]);
                for &sub in alt {
                    let mut next = BTreeSet::new();
                    for &p in &cur {
                        next.extend(ends(rules, s, sub, p));
                    }
                    cur = next;
                    if cur.is_empty() {
                        break;
                    }
                }
                out.extend(cur);
            }
        }
    }
    out
}

fn count(rules: &HashMap<usize, Rule>, msgs: &[&str]) -> usize {
    msgs.iter().filter(|m| ends(rules, m.as_bytes(), 0, 0).contains(&m.len())).count()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let (top, bottom) = data.trim().split_once("\n\n").unwrap();
    let msgs: Vec<&str> = bottom.lines().collect();
    let mut rules: HashMap<usize, Rule> = HashMap::new();
    for l in top.lines() {
        let (k, v) = l.split_once(": ").unwrap();
        let rule = if v.starts_with('"') {
            Rule::Lit(v.as_bytes()[1])
        } else {
            Rule::Alts(v.split(" | ").map(|a| a.split(' ').map(|x| x.parse().unwrap()).collect()).collect())
        };
        rules.insert(k.parse().unwrap(), rule);
    }
    println!("{}", count(&rules, &msgs));
    rules.insert(8, Rule::Alts(vec![vec![42], vec![42, 8]]));
    rules.insert(11, Rule::Alts(vec![vec![42, 31], vec![42, 11, 31]]));
    println!("{}", count(&rules, &msgs));
}
