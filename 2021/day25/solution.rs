// Simulate: all east-facing move simultaneously (with wrap), then all south-facing; stop at the first step with no move.
fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let mut grid: Vec<Vec<u8>> = data.split_whitespace().map(|l| l.bytes().collect()).collect();
    let (h, w) = (grid.len(), grid[0].len());
    let mut steps = 0;
    loop {
        steps += 1;
        let mut moved = false;
        for (ch, dy, dx) in [(b'>', 0, 1), (b'v', 1, 0)] {
            let mut movers = Vec::new();
            for y in 0..h {
                for x in 0..w {
                    if grid[y][x] == ch && grid[(y + dy) % h][(x + dx) % w] == b'.' {
                        movers.push((y, x));
                    }
                }
            }
            for &(y, x) in &movers {
                grid[y][x] = b'.';
                grid[(y + dy) % h][(x + dx) % w] = ch;
            }
            moved |= !movers.is_empty();
        }
        if !moved {
            break;
        }
    }
    println!("{}", steps);
    println!("*");
}
