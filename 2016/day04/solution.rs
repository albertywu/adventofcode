// Validate rooms by letter-frequency checksum; part 2 rotates names by the sector ID and finds the northpole room.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (mut total, mut north) = (0u32, 0u32);
    for line in data.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let d = line.rfind('-').unwrap();
        let b = line.find('[').unwrap();
        let body = &line[..d];
        let sector: u32 = line[d + 1..b].parse().unwrap();
        let check = &line[b + 1..line.len() - 1];
        let mut cnt = [0u32; 26];
        for ch in body.bytes().filter(|c| *c != b'-') {
            cnt[(ch - b'a') as usize] += 1;
        }
        let mut letters: Vec<usize> = (0..26).filter(|&i| cnt[i] > 0).collect();
        letters.sort_by(|&a, &b| cnt[b].cmp(&cnt[a]).then(a.cmp(&b)));
        let top: String = letters.iter().take(5).map(|&i| (b'a' + i as u8) as char).collect();
        if top != check {
            continue;
        }
        total += sector;
        let name: String = body
            .bytes()
            .map(|ch| if ch == b'-' { ' ' } else { (((ch - b'a') as u32 + sector) % 26 + 97) as u8 as char })
            .collect();
        if name.contains("northpole") {
            north = sector;
        }
    }
    println!("{}", total);
    println!("{}", north);
}
