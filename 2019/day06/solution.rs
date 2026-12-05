// Parent map; part 1 sums depths, part 2 is the tree distance between YOU's and SAN's parents.
use std::collections::HashMap;

fn ancestors<'a>(parent: &HashMap<&'a str, &'a str>, mut x: &'a str) -> Vec<&'a str> {
    let mut out = vec![];
    while let Some(&p) = parent.get(x) {
        out.push(p);
        x = p;
    }
    out
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut parent = HashMap::new();
    for line in text.split_whitespace() {
        let (a, b) = line.split_once(')').unwrap();
        parent.insert(b, a);
    }
    let total: usize = parent.keys().map(|x| ancestors(&parent, x).len()).sum();
    println!("{}", total);
    let you: HashMap<&str, usize> = ancestors(&parent, "YOU").into_iter().enumerate().map(|(i, a)| (a, i)).collect();
    for (j, a) in ancestors(&parent, "SAN").into_iter().enumerate() {
        if let Some(i) = you.get(a) {
            println!("{}", i + j);
            break;
        }
    }
}
