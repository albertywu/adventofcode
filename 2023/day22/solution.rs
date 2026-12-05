// Day 22: drop bricks in z order onto a height map, record who supports whom. Part 1: bricks nobody depends on solely; part 2: chain-reaction size per brick.
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut bricks: Vec<[i32; 6]> = data
        .trim()
        .lines()
        .map(|l| {
            let v: Vec<i32> = l.split(|c| c == ',' || c == '~').map(|x| x.parse().unwrap()).collect();
            [v[2].min(v[5]), v[2].max(v[5]), v[0].min(v[3]), v[0].max(v[3]), v[1].min(v[4]), v[1].max(v[4])]
        })
        .collect();
    bricks.sort();
    let n = bricks.len();
    let mut top: HashMap<(i32, i32), (i32, usize)> = HashMap::new();
    let mut below: Vec<HashSet<usize>> = vec![HashSet::new(); n];
    let mut above: Vec<HashSet<usize>> = vec![HashSet::new(); n];
    for (i, b) in bricks.iter().enumerate() {
        let mut cells = Vec::new();
        for x in b[2]..=b[3] {
            for y in b[4]..=b[5] {
                cells.push((x, y));
            }
        }
        let rest = cells.iter().map(|c| top.get(c).map_or(0, |t| t.0)).max().unwrap();
        for c in cells {
            if let Some(&(h, j)) = top.get(&c) {
                if h == rest {
                    below[i].insert(j);
                    above[j].insert(i);
                }
            }
            top.insert(c, (rest + b[1] - b[0] + 1, i));
        }
    }
    let p1 = (0..n).filter(|&i| above[i].iter().all(|&j| below[j].len() > 1)).count();
    println!("{}", p1);
    let mut total = 0;
    for i in 0..n {
        let mut fallen: HashSet<usize> = HashSet::from([i]);
        let mut queue = vec![i];
        while let Some(cur) = queue.pop() {
            for &j in &above[cur] {
                if !fallen.contains(&j) && below[j].iter().all(|b| fallen.contains(b)) {
                    fallen.insert(j);
                    queue.push(j);
                }
            }
        }
        total += fallen.len() - 1;
    }
    println!("{}", total);
}
