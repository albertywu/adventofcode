// Enhance on a grid that grows by 1 each step; the infinite background is tracked (it flips if rule[0] is '#').
fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let (head, body) = data.trim().split_once("\n\n").unwrap();
    let rule: Vec<usize> = head.chars().filter(|c| *c != '\n').map(|c| (c == '#') as usize).collect();
    let mut grid: Vec<Vec<usize>> = body.lines().map(|l| l.chars().map(|c| (c == '#') as usize).collect()).collect();
    let mut bg = 0usize;
    for i in 1..=50 {
        let (h, w) = (grid.len() as i32, grid[0].len() as i32);
        let at = |y: i32, x: i32| if y >= 0 && y < h && x >= 0 && x < w { grid[y as usize][x as usize] } else { bg };
        let mut out = Vec::new();
        for y in -1..=h {
            let mut row = Vec::new();
            for x in -1..=w {
                let mut idx = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        idx = idx * 2 + at(y + dy, x + dx);
                    }
                }
                row.push(rule[idx]);
            }
            out.push(row);
        }
        grid = out;
        bg = rule[if bg == 1 { 511 } else { 0 }];
        if i == 2 || i == 50 {
            println!("{}", grid.iter().map(|r| r.iter().sum::<usize>()).sum::<usize>());
        }
    }
}
