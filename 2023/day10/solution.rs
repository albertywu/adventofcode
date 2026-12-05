// Day 10: trace the loop from S; part 1 = loop length / 2; part 2 = shoelace area then Pick's theorem for interior tiles.
use std::fs;

fn delta(d: char) -> (i64, i64) {
    match d { 'N' => (-1, 0), 'S' => (1, 0), 'E' => (0, 1), _ => (0, -1) }
}
fn opp(d: char) -> char {
    match d { 'N' => 'S', 'S' => 'N', 'E' => 'W', _ => 'E' }
}
fn pipe(ch: u8) -> &'static str {
    match ch { b'|' => "NS", b'-' => "EW", b'L' => "NE", b'J' => "NW", b'7' => "SW", b'F' => "SE", _ => "" }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let g: Vec<&[u8]> = data.split_whitespace().map(|l| l.as_bytes()).collect();
    let (h, w) = (g.len() as i64, g[0].len() as i64);
    let (mut sr, mut sc) = (0i64, 0i64);
    for (r, row) in g.iter().enumerate() {
        if let Some(c) = row.iter().position(|&x| x == b'S') { sr = r as i64; sc = c as i64; }
    }
    let (mut r, mut c, mut d) = (0, 0, 'N');
    for dd in "NESW".chars() {
        d = dd;
        let (dr, dc) = delta(d);
        r = sr + dr; c = sc + dc;
        if r >= 0 && r < h && c >= 0 && c < w && pipe(g[r as usize][c as usize]).contains(opp(d)) { break; }
    }
    let mut pts = vec![(sr, sc)];
    while (r, c) != (sr, sc) {
        pts.push((r, c));
        d = pipe(g[r as usize][c as usize]).chars().find(|&x| x != opp(d)).unwrap();
        let (dr, dc) = delta(d);
        r += dr; c += dc;
    }
    let n = pts.len();
    let area2: i64 = (0..n).map(|i| {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        p.0 * q.1 - q.0 * p.1
    }).sum::<i64>().abs();
    println!("{}\n{}", n / 2, area2 / 2 - (n as i64) / 2 + 1);
}
