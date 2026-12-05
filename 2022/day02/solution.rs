// Rock-paper-scissors as 0/1/2: outcome = (b-a+1)%3; part 2 reads the second column as the outcome instead.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0i64, 0i64);
    for line in data.lines().filter(|l| l.len() >= 3) {
        let bytes = line.as_bytes();
        let a = bytes[0] as i64 - 65;
        let b = bytes[2] as i64 - 88;
        p1 += b + 1 + 3 * ((b - a + 4) % 3);
        p2 += (a + b + 2) % 3 + 1 + 3 * b;
    }
    println!("{}", p1);
    println!("{}", p2);
}
