// Day 6: 1000x1000 grid; part 1 on/off/toggle booleans, part 2 brightness (+1, -1 floored at 0, +2).
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut on = vec![false; 1_000_000];
    let mut bright = vec![0i64; 1_000_000];
    for line in text.lines() {
        let (cmd, rest) = if let Some(r) = line.strip_prefix("turn on ") {
            ("on", r)
        } else if let Some(r) = line.strip_prefix("turn off ") {
            ("off", r)
        } else if let Some(r) = line.strip_prefix("toggle ") {
            ("toggle", r)
        } else {
            continue;
        };
        let nums: Vec<usize> = rest
            .replace(" through ", ",")
            .split(',')
            .map(|n| n.trim().parse().unwrap())
            .collect();
        for x in nums[0]..=nums[2] {
            for y in nums[1]..=nums[3] {
                let i = x * 1000 + y;
                match cmd {
                    "on" => {
                        on[i] = true;
                        bright[i] += 1;
                    }
                    "off" => {
                        on[i] = false;
                        bright[i] = (bright[i] - 1).max(0);
                    }
                    _ => {
                        on[i] = !on[i];
                        bright[i] += 2;
                    }
                }
            }
        }
    }
    println!("{}", on.iter().filter(|&&b| b).count());
    println!("{}", bright.iter().sum::<i64>());
}
