// Part 1: per-column majority bit gives gamma, its complement epsilon. Part 2: repeatedly filter rows by the
// majority (ties -> 1) / minority (ties -> 0) bit of each column until one row remains.
use std::env;
use std::fs;

fn common(rs: &[&str], i: usize) -> u8 {
    let ones = rs.iter().filter(|r| r.as_bytes()[i] == b'1').count();
    if 2 * ones >= rs.len() { b'1' } else { b'0' }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let rows: Vec<&str> = text.split_whitespace().collect();
    let n = rows[0].len();
    let g: String = (0..n).map(|i| common(&rows, i) as char).collect();
    let gamma = i64::from_str_radix(&g, 2).unwrap();
    println!("{}", gamma * (!gamma & ((1i64 << n) - 1)));

    let rating = |keep_common: bool| -> i64 {
        let mut rs = rows.clone();
        let mut i = 0;
        while i < n && rs.len() > 1 {
            let c = common(&rs, i);
            rs.retain(|r| (r.as_bytes()[i] == c) == keep_common);
            i += 1;
        }
        i64::from_str_radix(rs[0], 2).unwrap()
    };
    println!("{}", rating(true) * rating(false));
}
