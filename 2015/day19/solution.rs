// Part 1: apply every rule at every match, count distinct results.
// Part 2: the grammar is binary-ish except Rn/Ar (parens) and Y (comma): steps = tokens - #Rn - #Ar - 2*#Y - 1.
use std::collections::HashSet;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let (rules_txt, mol) = text.trim().split_once("\n\n").unwrap();
    let mol = mol.trim();
    let mut out: HashSet<String> = HashSet::new();
    for l in rules_txt.lines() {
        let (a, b) = l.split_once(" => ").unwrap();
        for (i, _) in mol.match_indices(a) {
            out.insert(format!("{}{}{}", &mol[..i], b, &mol[i + a.len()..]));
        }
    }
    println!("{}", out.len());
    // tokenize into element names: an uppercase letter plus optional lowercase letters
    let mut tokens: Vec<String> = vec![];
    for c in mol.chars() {
        if c.is_ascii_uppercase() {
            tokens.push(c.to_string());
        } else {
            tokens.last_mut().unwrap().push(c);
        }
    }
    let mut special = 0;
    for t in &tokens {
        match t.as_str() {
            "Rn" | "Ar" => special += 1,
            "Y" => special += 2,
            _ => {}
        }
    }
    println!("{}", tokens.len() - special - 1);
}
