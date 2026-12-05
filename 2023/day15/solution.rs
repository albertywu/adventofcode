// Day 15: HASH algorithm; part 2 simulates 256 boxes of lenses (ordered Vecs) and sums focusing power.
use std::env;
use std::fs;

fn hash(s: &str) -> usize {
    s.bytes().fold(0, |v, c| (v + c as usize) * 17 % 256)
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let steps: Vec<&str> = data.trim().split(',').collect();
    let p1: usize = steps.iter().map(|s| hash(s)).sum();
    let mut boxes: Vec<Vec<(&str, usize)>> = vec![Vec::new(); 256];
    for s in &steps {
        if let Some(label) = s.strip_suffix('-') {
            boxes[hash(label)].retain(|l| l.0 != label);
        } else {
            let (label, f) = s.split_once('=').unwrap();
            let f: usize = f.parse().unwrap();
            let bx = &mut boxes[hash(label)];
            match bx.iter_mut().find(|l| l.0 == label) {
                Some(l) => l.1 = f,
                None => bx.push((label, f)),
            }
        }
    }
    let mut p2 = 0;
    for (b, bx) in boxes.iter().enumerate() {
        for (i, l) in bx.iter().enumerate() {
            p2 += (b + 1) * (i + 1) * l.1;
        }
    }
    println!("{}\n{}", p1, p2);
}
