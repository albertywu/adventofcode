// The four trap rules reduce to: new tile is a trap iff left != right. Count safe tiles over N rows.
fn safe_tiles(first: &str, rows: usize) -> usize {
    let w = first.len();
    let mut row: Vec<u8> = first.bytes().map(|c| (c == b'^') as u8).collect();
    let mut next = vec![0u8; w];
    let mut safe = 0;
    for _ in 0..rows {
        for i in 0..w {
            safe += (1 - row[i]) as usize;
            let l = if i > 0 { row[i - 1] } else { 0 };
            let r = if i + 1 < w { row[i + 1] } else { 0 };
            next[i] = l ^ r;
        }
        std::mem::swap(&mut row, &mut next);
    }
    safe
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let first = std::fs::read_to_string(path).unwrap().trim().to_string();
    println!("{}", safe_tiles(&first, 40));
    println!("{}", safe_tiles(&first, 400000));
}
