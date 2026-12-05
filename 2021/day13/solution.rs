// Fold the dot set (reflect coordinates past each fold line); part 1 = dots after first fold,
// part 2 = OCR the final 4x6 letter art.
use std::collections::HashSet;

const LETTERS: &str = "ABCEFGHIJKLOPRSUZ";
const GLYPHS: [&str; 17] = [
    ".##.#..##..######..##..#",
    "###.#..####.#..##..####.",
    ".##.#..##...#...#..#.##.",
    "#####...###.#...#...####",
    "#####...###.#...#...#...",
    ".##.#..##...#.###..#.###",
    "#..##..######..##..##..#",
    ".###..#...#...#...#..###",
    "..##...#...#...##..#.##.",
    "#..##.#.##..#.#.#.#.#..#",
    "#...#...#...#...#...####",
    ".##.#..##..##..##..#.##.",
    "###.#..##..####.#...#...",
    "###.#..##..####.#.#.#..#",
    ".####...#....##....####.",
    "#..##..##..##..##..#.##.",
    "####...#..#..#..#...####",
];

fn ocr(dots: &HashSet<(i32, i32)>, width: i32) -> String {
    let mut out = String::new();
    for i in 0..(width + 1) / 5 {
        let mut key = String::new();
        for y in 0..6 {
            for x in 0..4 {
                key.push(if dots.contains(&(5 * i + x, y)) { '#' } else { '.' });
            }
        }
        match GLYPHS.iter().position(|g| *g == key) {
            Some(p) => out.push(LETTERS.as_bytes()[p] as char),
            None => out.push('?'),
        }
    }
    out
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let (top, bottom) = data.split_once("\n\n").unwrap();
    let mut dots: HashSet<(i32, i32)> = top
        .lines()
        .map(|l| {
            let (x, y) = l.split_once(',').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();
    let (mut part1, mut width) = (0, 0);
    for (n, line) in bottom.lines().enumerate() {
        let v: i32 = line.split('=').nth(1).unwrap().parse().unwrap();
        let axis_x = line.contains("x=");
        dots = dots
            .iter()
            .map(|&(x, y)| {
                if axis_x && x > v {
                    (2 * v - x, y)
                } else if !axis_x && y > v {
                    (x, 2 * v - y)
                } else {
                    (x, y)
                }
            })
            .collect();
        if axis_x {
            width = v;
        }
        if n == 0 {
            part1 = dots.len();
        }
    }
    println!("{}", part1);
    println!("{}", ocr(&dots, width));
}
