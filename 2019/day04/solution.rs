// Brute-force the range: digits non-decreasing; part 1 needs a run >= 2, part 2 a run of exactly 2.
fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let (a, b) = text.trim().split_once('-').unwrap();
    let (lo, hi): (u32, u32) = (a.parse().unwrap(), b.parse().unwrap());
    let (mut p1, mut p2) = (0, 0);
    for n in lo..=hi {
        let d: Vec<u8> = n.to_string().into_bytes();
        if d.windows(2).any(|w| w[1] < w[0]) {
            continue;
        }
        let mut runs = vec![];
        let mut i = 0;
        while i < d.len() {
            let mut j = i;
            while j < d.len() && d[j] == d[i] {
                j += 1;
            }
            runs.push(j - i);
            i = j;
        }
        if runs.iter().any(|&r| r >= 2) {
            p1 += 1;
        }
        if runs.contains(&2) {
            p2 += 1;
        }
    }
    println!("{}\n{}", p1, p2);
}
