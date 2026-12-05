// Walk the path: go straight, at '+' turn to the perpendicular side that has track; collect letters and count steps.
use std::fs;

fn main() {
    let file = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(file).unwrap();
    let mut grid: Vec<&[u8]> = text.split('\n').map(|l| l.as_bytes()).collect();
    while grid.last().map_or(false, |l| l.iter().all(|&b| b == b' ')) {
        grid.pop();
    }
    let at = |r: i32, c: i32| -> u8 {
        if r >= 0 && (r as usize) < grid.len() && c >= 0 && (c as usize) < grid[r as usize].len() {
            grid[r as usize][c as usize]
        } else {
            b' '
        }
    };
    let (mut r, mut c) = (0i32, grid[0].iter().position(|&b| b == b'|').unwrap() as i32);
    let (mut dr, mut dc) = (1i32, 0i32);
    let mut letters = String::new();
    let mut steps = 0;
    while at(r, c) != b' ' {
        let ch = at(r, c);
        if ch.is_ascii_alphabetic() {
            letters.push(ch as char);
        } else if ch == b'+' {
            for (ndr, ndc) in [(dc, dr), (-dc, -dr)] {
                if at(r + ndr, c + ndc) != b' ' {
                    dr = ndr;
                    dc = ndc;
                    break;
                }
            }
        }
        steps += 1;
        r += dr;
        c += dc;
    }
    println!("{}", letters);
    println!("{}", steps);
}
