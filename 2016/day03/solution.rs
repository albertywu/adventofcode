// Count valid triangles (two shorter sides sum > longest): by rows, then by vertical triples of columns.
use std::env;
use std::fs;

fn ok(mut t: [i32; 3]) -> bool {
    t.sort();
    t[0] + t[1] > t[2]
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let rows: Vec<[i32; 3]> = data
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i32> = l.split_whitespace().map(|s| s.parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect();
    let p1 = rows.iter().filter(|r| ok(**r)).count();
    let mut p2 = 0;
    let mut i = 0;
    while i + 2 < rows.len() {
        for c in 0..3 {
            if ok([rows[i][c], rows[i + 1][c], rows[i + 2][c]]) {
                p2 += 1;
            }
        }
        i += 3;
    }
    println!("{}", p1);
    println!("{}", p2);
}
