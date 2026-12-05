// Day 4: passports are blank-line separated key:value records; part 1 needs 7 fields, part 2 validates values.
use std::collections::HashMap;
use std::env;
use std::fs;

fn num(s: &str, lo: u32, hi: u32) -> bool {
    s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<u32>().map_or(false, |n| n >= lo && n <= hi)
}

fn valid(k: &str, s: &str) -> bool {
    match k {
        "byr" => num(s, 1920, 2002),
        "iyr" => num(s, 2010, 2020),
        "eyr" => num(s, 2020, 2030),
        "hgt" => {
            if let Some(n) = s.strip_suffix("cm") {
                num(n, 150, 193)
            } else if let Some(n) = s.strip_suffix("in") {
                num(n, 59, 76)
            } else {
                false
            }
        }
        "hcl" => {
            s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        }
        "ecl" => ["amb", "blu", "brn", "gry", "grn", "hzl", "oth"].contains(&s),
        "pid" => s.len() == 9 && s.bytes().all(|b| b.is_ascii_digit()),
        _ => false,
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let keys = ["byr", "iyr", "eyr", "hgt", "hcl", "ecl", "pid"];
    let (mut p1, mut p2) = (0, 0);
    for rec in text.trim().split("\n\n") {
        let f: HashMap<&str, &str> = rec.split_whitespace().map(|x| x.split_once(':').unwrap()).collect();
        if keys.iter().all(|k| f.contains_key(k)) {
            p1 += 1;
            if keys.iter().all(|k| valid(k, f[k])) {
                p2 += 1;
            }
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
