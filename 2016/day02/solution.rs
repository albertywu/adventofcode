// Simulate moves on two keypad layouts; a move onto a blank cell is ignored.
use std::env;
use std::fs;

fn code(pad: &[&str], lines: &[&str]) -> String {
    let (mut r, mut c) = (0i32, 0i32);
    for (i, row) in pad.iter().enumerate() {
        if let Some(j) = row.find('5') {
            r = i as i32;
            c = j as i32;
        }
    }
    let mut out = String::new();
    for ln in lines {
        for ch in ln.chars() {
            let (mut nr, mut nc) = (r, c);
            match ch {
                'U' => nr -= 1,
                'D' => nr += 1,
                'L' => nc -= 1,
                _ => nc += 1,
            }
            if nr >= 0 && (nr as usize) < pad.len() && nc >= 0 && (nc as usize) < pad[nr as usize].len()
                && pad[nr as usize].as_bytes()[nc as usize] != b' '
            {
                r = nr;
                c = nc;
            }
        }
        out.push(pad[r as usize].as_bytes()[c as usize] as char);
    }
    out
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = data.split_whitespace().collect();
    println!("{}", code(&["123", "456", "789"], &lines));
    println!("{}", code(&["  1  ", " 234 ", "56789", " ABC ", "  D  "], &lines));
}
