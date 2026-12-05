// Expand with the dragon curve, then checksum: the final checksum bit of each block of 2^k chars (2^k = largest
// power of two dividing the length) is 1 iff the block has an even number of ones.
fn solve(init: &str, length: usize) -> String {
    let mut a: Vec<u8> = init.bytes().map(|c| c - b'0').collect();
    while a.len() < length {
        let n = a.len();
        a.push(0);
        for i in (0..n).rev() {
            let v = 1 - a[i];
            a.push(v);
        }
    }
    let block = length & length.wrapping_neg();
    a[..length]
        .chunks(block)
        .map(|c| if c.iter().map(|&v| v as usize).sum::<usize>() % 2 == 0 { '1' } else { '0' })
        .collect()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let init = std::fs::read_to_string(path).unwrap().trim().to_string();
    println!("{}", solve(&init, 272));
    println!("{}", solve(&init, 35651584));
}
