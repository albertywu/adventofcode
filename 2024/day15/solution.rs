// Simulate pushes on the grid. Part 2 widens the map; a push collects every cell that must move (BFS).
use std::collections::HashSet;
use std::env;
use std::fs;

fn run(rows: &[String], moves: &[u8], boxch: u8) -> usize {
    let mut g: Vec<Vec<u8>> = rows.iter().map(|r| r.bytes().collect()).collect();
    let (mut r, mut c) = (0i32, 0i32);
    for (i, row) in g.iter().enumerate() {
        if let Some(j) = row.iter().position(|&b| b == b'@') {
            r = i as i32;
            c = j as i32;
        }
    }
    for &m in moves {
        let (dr, dc): (i32, i32) = match m {
            b'^' => (-1, 0),
            b'v' => (1, 0),
            b'<' => (0, -1),
            _ => (0, 1),
        };
        let mut todo: Vec<(i32, i32)> = vec![(r, c)];
        let mut seen: HashSet<(i32, i32)> = HashSet::new();
        seen.insert((r, c));
        let mut ok = true;
        let mut i = 0;
        while i < todo.len() && ok {
            let (ny, nx) = (todo[i].0 + dr, todo[i].1 + dc);
            i += 1;
            let mut nxt: Vec<(i32, i32)> = vec![];
            match g[ny as usize][nx as usize] {
                b'#' => ok = false,
                b'O' => nxt.push((ny, nx)),
                b'[' => {
                    nxt.push((ny, nx));
                    if dc == 0 {
                        nxt.push((ny, nx + 1));
                    }
                }
                b']' => {
                    nxt.push((ny, nx));
                    if dc == 0 {
                        nxt.push((ny, nx - 1));
                    }
                }
                _ => {}
            }
            for p in nxt {
                if seen.insert(p) {
                    todo.push(p);
                }
            }
        }
        if !ok {
            continue;
        }
        let vals: Vec<u8> = todo.iter().map(|&(y, x)| g[y as usize][x as usize]).collect();
        for &(y, x) in &todo {
            g[y as usize][x as usize] = b'.';
        }
        for (k, &(y, x)) in todo.iter().enumerate() {
            g[(y + dr) as usize][(x + dc) as usize] = vals[k];
        }
        r += dr;
        c += dc;
    }
    let mut sum = 0;
    for (y, row) in g.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            if ch == boxch {
                sum += 100 * y + x;
            }
        }
    }
    sum
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (top, mv) = text.trim().split_once("\n\n").unwrap();
    let moves: Vec<u8> = mv.bytes().filter(|&b| b != b'\n').collect();
    let rows: Vec<String> = top.lines().map(|s| s.to_string()).collect();
    let wide: Vec<String> = rows
        .iter()
        .map(|row| {
            row.chars()
                .map(|ch| match ch {
                    '#' => "##",
                    'O' => "[]",
                    '.' => "..",
                    _ => "@.",
                })
                .collect()
        })
        .collect();
    println!("{}", run(&rows, &moves, b'O'));
    println!("{}", run(&wide, &moves, b'['));
}
