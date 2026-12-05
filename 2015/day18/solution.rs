// Game of life on the grid for 100 steps; part 2 forces the four corners to stay on.
fn run(init: &Vec<Vec<bool>>, stuck: bool) -> usize {
    let h = init.len();
    let w = init[0].len();
    let mut g = init.clone();
    let pin = |g: &mut Vec<Vec<bool>>| {
        if stuck {
            for &y in &[0, h - 1] {
                for &x in &[0, w - 1] {
                    g[y][x] = true;
                }
            }
        }
    };
    pin(&mut g);
    for _ in 0..100 {
        let mut n = vec![vec![false; w]; h];
        for y in 0..h {
            for x in 0..w {
                let mut c = 0;
                for j in y.saturating_sub(1)..(y + 2).min(h) {
                    for i in x.saturating_sub(1)..(x + 2).min(w) {
                        if g[j][i] {
                            c += 1;
                        }
                    }
                }
                if g[y][x] {
                    c -= 1;
                }
                n[y][x] = c == 3 || (g[y][x] && c == 2);
            }
        }
        g = n;
        pin(&mut g);
    }
    g.iter().map(|r| r.iter().filter(|&&v| v).count()).sum()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let init: Vec<Vec<bool>> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().chars().map(|c| c == '#').collect())
        .collect();
    println!("{}", run(&init, false));
    println!("{}", run(&init, true));
}
