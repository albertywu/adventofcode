// Count lock/key pairs whose column heights sum to at most 5 in every column. Part 2 is the free star.
fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let (mut locks, mut keys) = (Vec::new(), Vec::new());
    for block in text.trim().split("\n\n") {
        let rows: Vec<&[u8]> = block.lines().map(|r| r.as_bytes()).collect();
        let h: Vec<i32> = (0..rows[0].len())
            .map(|c| rows.iter().filter(|r| r[c] == b'#').count() as i32 - 1)
            .collect();
        if rows[0][0] == b'#' { locks.push(h) } else { keys.push(h) }
    }
    let n = locks
        .iter()
        .map(|l| keys.iter().filter(|k| l.iter().zip(k.iter()).all(|(a, b)| a + b <= 5)).count())
        .sum::<usize>();
    println!("{}", n);
    println!("*");
}
