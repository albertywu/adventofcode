// Simulate carts tick by tick in (row, col) order; crashed carts are removed immediately.
// Part 1: first crash position; part 2: position of the last surviving cart after its tick.
use std::fs;

struct Cart {
    r: usize,
    c: usize,
    d: usize,
    t: usize,
    dead: bool,
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut grid: Vec<Vec<u8>> = text.lines().filter(|l| !l.is_empty()).map(|l| l.bytes().collect()).collect();
    let dr: [i32; 4] = [-1, 0, 1, 0];
    let dc: [i32; 4] = [0, 1, 0, -1];
    let mut carts: Vec<Cart> = Vec::new();
    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            if let Some(d) = "^>v<".bytes().position(|b| b == grid[r][c]) {
                carts.push(Cart { r, c, d, t: 0, dead: false });
                grid[r][c] = if d % 2 == 1 { b'-' } else { b'|' };
            }
        }
    }
    let slash = [1, 0, 3, 2];
    let back = [3, 2, 1, 0];
    let turn = [3, 0, 1];
    let mut first = String::new();
    while carts.len() > 1 {
        carts.sort_by_key(|k| (k.r, k.c));
        for i in 0..carts.len() {
            if carts[i].dead {
                continue;
            }
            let k = &mut carts[i];
            k.r = (k.r as i32 + dr[k.d]) as usize;
            k.c = (k.c as i32 + dc[k.d]) as usize;
            match grid[k.r][k.c] {
                b'/' => k.d = slash[k.d],
                b'\\' => k.d = back[k.d],
                b'+' => {
                    k.d = (k.d + turn[k.t % 3]) % 4;
                    k.t += 1;
                }
                _ => {}
            }
            let (r, c) = (carts[i].r, carts[i].c);
            if let Some(j) = (0..carts.len()).find(|&j| j != i && !carts[j].dead && carts[j].r == r && carts[j].c == c) {
                carts[i].dead = true;
                carts[j].dead = true;
                if first.is_empty() {
                    first = format!("{},{}", c, r);
                }
            }
        }
        carts.retain(|k| !k.dead);
    }
    println!("{}", first);
    println!("{},{}", carts[0].c, carts[0].r);
}
