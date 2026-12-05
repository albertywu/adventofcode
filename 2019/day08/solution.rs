// Split into 25x6 layers; part 1 checks the layer with fewest zeros, part 2 stacks layers (first non-2 pixel) and OCRs.

const FONT: [(&str, char); 18] = [
    (".##.#..##..######..##..#", 'A'), ("###.#..####.#..##..####.", 'B'),
    (".##.#..##...#...#..#.##.", 'C'), ("#####...###.#...#...####", 'E'),
    ("#####...###.#...#...#...", 'F'), (".##.#..##...#.###..#.###", 'G'),
    ("#..##..######..##..##..#", 'H'), (".###..#...#...#...#..###", 'I'),
    ("..##...#...#...##..#.##.", 'J'), ("#..##.#.##..#.#.#.#.#..#", 'K'),
    ("#...#...#...#...#...####", 'L'), (".##.#..##..##..##..#.##.", 'O'),
    ("###.#..##..####.#...#...", 'P'), ("###.#..##..####.#.#.#..#", 'R'),
    (".####...#....##....####.", 'S'), ("#..##..##..##..##..#.##.", 'U'),
    ("#..##..#.#.#..#...#...#.", 'Y'), ("####...#..#..#..#...####", 'Z'),
];

/// Read 4x6 glyphs spaced 5 columns apart; '?' for unknown shapes.
fn ocr(rows: &[String]) -> String {
    let mut out = String::new();
    let mut x = 0;
    while x + 4 <= rows[0].len() {
        let key: String = rows.iter().map(|r| &r[x..x + 4]).collect();
        out.push(FONT.iter().find(|(k, _)| *k == key).map_or('?', |&(_, c)| c));
        x += 5;
    }
    out
}

const W: usize = 25;
const H: usize = 6;

fn count(s: &str, ch: char) -> usize {
    s.chars().filter(|&c| c == ch).count()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let data = text.trim();
    let n = W * H;
    let layers: Vec<&str> = (0..data.len()).step_by(n).map(|i| &data[i..i + n]).collect();
    let best = layers.iter().min_by_key(|l| count(l, '0')).unwrap();
    println!("{}", count(best, '1') * count(best, '2'));
    let mut rows = vec![String::new(); H];
    for i in 0..n {
        let p = layers.iter().map(|l| l.as_bytes()[i]).find(|&c| c != b'2').unwrap();
        rows[i / W].push(if p == b'1' { '#' } else { '.' });
    }
    println!("{}", ocr(&rows));
}
