// Simulate the 50x6 screen (rect / rotate row / rotate column); part 2 reads the lit pixels with a 5x6-cell OCR.
use std::collections::HashMap;
use std::env;
use std::fs;

const W: usize = 50;
const H: usize = 6;

// 6 rows per glyph, '/'-separated; narrower rows are padded to the 5-column cell.
const FONT: [(char, &str); 17] = [
    ('A', ".##./#..#/#..#/####/#..#/#..#"), ('B', "###./#..#/###./#..#/#..#/###."), ('C', ".##./#..#/#.../#.../#..#/.##."),
    ('E', "####/#.../###./#.../#.../####"), ('F', "####/#.../###./#.../#.../#..."), ('G', ".##./#..#/#.../#.##/#..#/.###"),
    ('H', "#..#/#..#/####/#..#/#..#/#..#"), ('I', ".###/..#./..#./..#./..#./.###"), ('J', "..##/...#/...#/...#/#..#/.##."),
    ('K', "#..#/#.#./##../#.#./#.#./#..#"), ('L', "#.../#.../#.../#.../#.../####"), ('O', ".##./#..#/#..#/#..#/#..#/.##."),
    ('P', "###./#..#/#..#/###./#.../#..."), ('R', "###./#..#/#..#/###./#.#./#..#"), ('S', ".###/#.../#.../.##./...#/###."),
    ('U', "#..#/#..#/#..#/#..#/#..#/.##."), ('Z', "####/...#/..#./.#../#.../####"),
];
const Y_GLYPH: &str = "#...#/#...#/.#.#./..#../..#../..#..";

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let mut glyphs: HashMap<String, char> = HashMap::new();
    let all = FONT.iter().cloned().chain(std::iter::once(('Y', Y_GLYPH)));
    for (k, v) in all {
        let cell: String = v.split('/').map(|r| format!("{:.<5}", r)).collect();
        glyphs.insert(cell, k);
    }
    let data = fs::read_to_string(path).unwrap();
    let mut g = [[0u8; W]; H];
    for l in data.lines() {
        let t: Vec<&str> = l.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        if t[0] == "rect" {
            let ab: Vec<usize> = t[1].split('x').map(|s| s.parse().unwrap()).collect();
            for y in 0..ab[1] {
                for x in 0..ab[0] {
                    g[y][x] = 1;
                }
            }
        } else if t[1] == "row" {
            let y: usize = t[2][2..].parse().unwrap();
            let n: usize = t[4].parse().unwrap();
            let row = g[y];
            for x in 0..W {
                g[y][(x + n) % W] = row[x];
            }
        } else {
            let x: usize = t[2][2..].parse().unwrap();
            let n: usize = t[4].parse().unwrap();
            let col: Vec<u8> = (0..H).map(|y| g[y][x]).collect();
            for y in 0..H {
                g[(y + n) % H][x] = col[y];
            }
        }
    }
    let lit: u32 = g.iter().flatten().map(|&v| v as u32).sum();
    println!("{}", lit);
    let mut out = String::new();
    for c in (0..W).step_by(5) {
        let mut cell = String::new();
        for y in 0..H {
            for x in c..c + 5 {
                cell.push(if g[y][x] == 1 { '#' } else { '.' });
            }
        }
        out.push(*glyphs.get(&cell).unwrap_or(&'?'));
    }
    println!("{}", out);
}
