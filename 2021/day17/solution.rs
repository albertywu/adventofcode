// Brute-force simulation over all plausible initial velocities (bounded by the target box).
fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let mut nums = Vec::new();
    let mut cur = String::new();
    for c in data.chars().chain(" ".chars()) {
        if c.is_ascii_digit() || (c == '-' && cur.is_empty()) {
            cur.push(c);
        } else if !cur.is_empty() {
            if let Ok(v) = cur.parse::<i32>() {
                nums.push(v);
            }
            cur.clear();
        }
    }
    let (x0, x1, y0, y1) = (nums[0], nums[1], nums[2], nums[3]);
    let (mut best, mut count) = (i32::MIN, 0);
    for vx0 in 0..=x1 {
        for vy0 in y0..=-y0 {
            let (mut x, mut y, mut top, mut vx, mut vy) = (0, 0, 0, vx0, vy0);
            while x <= x1 && y >= y0 {
                x += vx;
                y += vy;
                top = top.max(y);
                if vx > 0 {
                    vx -= 1;
                }
                vy -= 1;
                if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
                    count += 1;
                    best = best.max(top);
                    break;
                }
            }
        }
    }
    println!("{}", best);
    println!("{}", count);
}
