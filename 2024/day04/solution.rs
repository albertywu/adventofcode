// Day 4: count XMAS in 8 directions; part 2 counts X-shaped MAS (both diagonals are MAS/SAM around an A).
fn ms(a: u8, b: u8) -> bool { (a == b'M' && b == b'S') || (a == b'S' && b == b'M') }
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let g: Vec<&[u8]> = s.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().as_bytes()).collect();
    let (h, w) = (g.len() as i32, g[0].len() as i32);
    let (mut p1, mut p2) = (0, 0);
    for r in 0..h {
        for c in 0..w {
            for dr in -1..=1 {
                for dc in -1..=1 {
                    if dr == 0 && dc == 0 { continue; }
                    let ok = (0..4).all(|k| {
                        let (y, x) = (r + dr * k, c + dc * k);
                        y >= 0 && y < h && x >= 0 && x < w && g[y as usize][x as usize] == b"XMAS"[k as usize]
                    });
                    if ok { p1 += 1; }
                }
            }
            let at = |y: i32, x: i32| g[y as usize][x as usize];
            if g[r as usize][c as usize] == b'A' && r > 0 && r < h - 1 && c > 0 && c < w - 1
                && ms(at(r - 1, c - 1), at(r + 1, c + 1)) && ms(at(r - 1, c + 1), at(r + 1, c - 1)) {
                p2 += 1;
            }
        }
    }
    println!("{}\n{}", p1, p2);
}
