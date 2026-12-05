// Aunt Sue: filter by the known readings; part 2 uses ">" for cats/trees and "<" for pomeranians/goldfish.
fn target(k: &str) -> i64 {
    match k {
        "children" => 3,
        "cats" => 7,
        "samoyeds" => 2,
        "pomeranians" => 3,
        "akitas" => 0,
        "vizslas" => 0,
        "goldfish" => 5,
        "trees" => 3,
        "cars" => 2,
        "perfumes" => 1,
        _ => panic!("unknown {}", k),
    }
}

fn ok(k: &str, v: i64, part2: bool) -> bool {
    match (part2, k) {
        (true, "cats") | (true, "trees") => v > target(k),
        (true, "pomeranians") | (true, "goldfish") => v < target(k),
        _ => v == target(k),
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut sues: Vec<(i64, Vec<(String, i64)>)> = vec![];
    for line in text.lines() {
        let Some((head, rest)) = line.split_once(": ") else { continue };
        let id: i64 = head.trim_start_matches("Sue ").parse().unwrap();
        let props = rest
            .split(", ")
            .map(|p| {
                let (k, v) = p.split_once(": ").unwrap();
                (k.to_string(), v.parse().unwrap())
            })
            .collect();
        sues.push((id, props));
    }
    for part2 in [false, true] {
        let found = sues.iter().find(|(_, props)| props.iter().all(|(k, v)| ok(k, *v, part2))).unwrap();
        println!("{}", found.0);
    }
}
