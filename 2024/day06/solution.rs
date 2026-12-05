// Day 6: simulate the guard (turn right at '#'). Part 2: try an obstacle on each visited cell, detect loops by repeated (pos, dir).
struct Grid { h: i32, w: i32, wall: Vec<bool>, sr: i32, sc: i32 }

// returns visited cells, or None on a loop
fn walk(g: &Grid, extra: i32) -> Option<Vec<i32>> {
    let dr = [-1, 0, 1, 0];
    let dc = [0, 1, 0, -1];
    let mut seen = vec![false; (g.h * g.w * 4) as usize];
    let mut cells = vec![];
    let (mut r, mut c, mut d) = (g.sr, g.sc, 0usize);
    loop {
        let k = ((r * g.w + c) * 4) as usize + d;
        if seen[k] { return None; }
        let b = k - d;
        if !(seen[b] || seen[b + 1] || seen[b + 2] || seen[b + 3]) { cells.push(r * g.w + c); }
        seen[k] = true;
        let (nr, nc) = (r + dr[d], c + dc[d]);
        if nr < 0 || nr >= g.h || nc < 0 || nc >= g.w { return Some(cells); }
        if g.wall[(nr * g.w + nc) as usize] || nr * g.w + nc == extra { d = (d + 1) % 4; } else { r = nr; c = nc; }
    }
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let rows: Vec<&str> = s.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    let (h, w) = (rows.len() as i32, rows[0].len() as i32);
    let mut g = Grid { h, w, wall: vec![false; (h * w) as usize], sr: 0, sc: 0 };
    for (r, row) in rows.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            g.wall[r * w as usize + c] = ch == b'#';
            if ch == b'^' { g.sr = r as i32; g.sc = c as i32; }
        }
    }
    let path = walk(&g, -1).unwrap();
    println!("{}", path.len());
    let start = g.sr * w + g.sc;
    let p2 = path.iter().filter(|&&q| q != start && walk(&g, q).is_none()).count();
    println!("{}", p2);
}
