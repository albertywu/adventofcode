// Run the CPU: x is tracked per cycle. p1 sums cycle*x at cycles 20,60,..; p2 draws a CRT and OCRs the 4x6 letters.
use std::env;
use std::fs;

const FONT: [(&str, char); 18] = [
    (".##.#..##..######..##..#", 'A'),
    ("###.#..####.#..##..####.", 'B'),
    (".##.#..##...#...#..#.##.", 'C'),
    ("#####...###.#...#...####", 'E'),
    ("#####...###.#...#...#...", 'F'),
    (".##.#..##...#.###..#.###", 'G'),
    ("#..##..######..##..##..#", 'H'),
    (".###..#...#...#...#..###", 'I'),
    ("..##...#...#...##..#.##.", 'J'),
    ("#..##.#.##..#.#.#.#.#..#", 'K'),
    ("#...#...#...#...#...####", 'L'),
    (".##.#..##..##..##..#.##.", 'O'),
    ("###.#..##..####.#...#...", 'P'),
    ("###.#..##..####.#.#.#..#", 'R'),
    (".####...#....##....####.", 'S'),
    ("#..##..##..##..##..#.##.", 'U'),
    ("#..##..#.##...#...#...#.", 'Y'),
    ("####...#..#..#..#...####", 'Z'),
];

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut xs: Vec<i64> = vec![]; // x during each cycle
    let mut x = 1i64;
    for line in data.lines() {
        if line == "noop" {
            xs.push(x);
        } else if !line.is_empty() {
            xs.push(x);
            xs.push(x);
            x += line.split_whitespace().nth(1).unwrap().parse::<i64>().unwrap();
        }
    }
    let p1: i64 = (19..xs.len()).step_by(40).map(|i| (i as i64 + 1) * xs[i]).sum();
    println!("{}", p1);
    let screen: Vec<String> = (0..6)
        .map(|r| {
            (0..40)
                .map(|c| if (c as i64 - xs[r * 40 + c]).abs() <= 1 { '#' } else { '.' })
                .collect()
        })
        .collect();
    let mut word = String::new();
    for c in (0..40).step_by(5) {
        let key: String = screen.iter().map(|row| &row[c..c + 4]).collect();
        word.push(FONT.iter().find(|(k, _)| *k == key).map_or('?', |(_, l)| *l));
    }
    println!("{}", word);
}
