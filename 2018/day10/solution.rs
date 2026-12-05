// Step time until the points' bounding box height is minimal (message converged), then OCR the 6x10 glyphs.
use std::collections::HashSet;
use std::env;
use std::fs;

const GLYPHS: [(&str, char); 15] = [
    ("..##../.#..#./#....#/#....#/#....#/######/#....#/#....#/#....#/#....#", 'A'),
    ("#####./#....#/#....#/#....#/#####./#....#/#....#/#....#/#....#/#####.", 'B'),
    (".####./#....#/#...../#...../#...../#...../#...../#...../#....#/.####.", 'C'),
    ("######/#...../#...../#...../#####./#...../#...../#...../#...../######", 'E'),
    ("######/#...../#...../#...../#####./#...../#...../#...../#...../#.....", 'F'),
    (".####./#....#/#...../#...../#...../#..###/#....#/#....#/#...##/.###.#", 'G'),
    ("#....#/#....#/#....#/#....#/######/#....#/#....#/#....#/#....#/#....#", 'H'),
    ("...###/....#./....#./....#./....#./....#./....#./#...#./#...#./.###..", 'J'),
    ("#....#/#...#./#..#../#.#.../##..../##..../#.#.../#..#../#...#./#....#", 'K'),
    ("#...../#...../#...../#...../#...../#...../#...../#...../#...../######", 'L'),
    ("#....#/##...#/##...#/#.#..#/#.#..#/#..#.#/#..#.#/#...##/#...##/#....#", 'N'),
    ("#####./#....#/#....#/#....#/#####./#...../#...../#...../#...../#.....", 'P'),
    ("#####./#....#/#....#/#....#/#####./#..#../#...#./#...#./#....#/#....#", 'R'),
    ("#....#/#....#/.#..#./.#..#./..##../..##../.#..#./.#..#./#....#/#....#", 'X'),
    ("######/.....#/.....#/....#./...#../..#.../.#..../#...../#...../######", 'Z'),
];

fn height(pts: &[[i64; 4]], t: i64) -> i64 {
    let ys = pts.iter().map(|p| p[1] + p[3] * t);
    ys.clone().max().unwrap() - ys.min().unwrap()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let pts: Vec<[i64; 4]> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i64> = l
                .split(|c: char| !(c.is_ascii_digit() || c == '-'))
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            [v[0], v[1], v[2], v[3]]
        })
        .collect();
    let mut t = 0;
    while height(&pts, t + 1) < height(&pts, t) {
        t += 1;
    }
    let cells: HashSet<(i64, i64)> = pts.iter().map(|p| (p[0] + p[2] * t, p[1] + p[3] * t)).collect();
    let minx = cells.iter().map(|c| c.0).min().unwrap();
    let maxx = cells.iter().map(|c| c.0).max().unwrap();
    let miny = cells.iter().map(|c| c.1).min().unwrap();
    let width = maxx - minx + 1;
    let mut out = String::new();
    for i in 0..(width + 2) / 8 {
        let rows: Vec<String> = (0..10)
            .map(|r| {
                (0..6)
                    .map(|c| if cells.contains(&(minx + 8 * i + c, miny + r)) { '#' } else { '.' })
                    .collect()
            })
            .collect();
        let key = rows.join("/");
        out.push(GLYPHS.iter().find(|g| g.0 == key).map(|g| g.1).unwrap_or('?'));
    }
    println!("{}", out);
    println!("{}", t);
}
