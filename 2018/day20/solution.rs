// Walk the regex with a stack of branch start rooms, recording the distance of each room
// (min of existing, previous room + 1). Part 1: max distance; part 2: rooms >= 1000 doors away.
use std::collections::HashMap;
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let rx = text.trim().as_bytes();
    let mut dist: HashMap<(i32, i32), i32> = HashMap::new();
    dist.insert((0, 0), 0);
    let mut stack: Vec<(i32, i32)> = Vec::new();
    let mut pos = (0, 0);
    for &ch in &rx[1..rx.len() - 1] {
        let mv = match ch {
            b'N' => Some((0, -1)),
            b'S' => Some((0, 1)),
            b'E' => Some((1, 0)),
            b'W' => Some((-1, 0)),
            _ => None,
        };
        if let Some((dx, dy)) = mv {
            let d = dist[&pos];
            pos = (pos.0 + dx, pos.1 + dy);
            let e = dist.entry(pos).or_insert(i32::MAX);
            *e = (*e).min(d + 1);
        } else if ch == b'(' {
            stack.push(pos);
        } else if ch == b'|' {
            pos = *stack.last().unwrap();
        } else if ch == b')' {
            pos = stack.pop().unwrap();
        }
    }
    println!("{}", dist.values().max().unwrap());
    println!("{}", dist.values().filter(|&&d| d >= 1000).count());
}
