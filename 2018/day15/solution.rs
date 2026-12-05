// Direct simulation of the combat. Movement uses a BFS from the unit to find the nearest
// in-range square (ties by reading order), then BFS from that target to pick the first step.
// Part 2: raise elf attack power until the elves win without losing anyone.
use std::fs;

#[derive(Clone)]
struct Unit {
    p: usize,
    t: u8,
    hp: i32,
}

struct Map {
    w: usize,
    h: usize,
    dirs: [isize; 4],
    wall: Vec<bool>,
    cells: Vec<u8>,
}

fn nb(p: usize, d: isize) -> usize {
    (p as isize + d) as usize
}

fn bfs(m: &Map, occ: &[bool], src: usize) -> Vec<i32> {
    let mut dist = vec![-1; m.w * m.h];
    dist[src] = 0;
    let mut q = vec![src];
    let mut i = 0;
    while i < q.len() {
        let p = q[i];
        i += 1;
        for &d in &m.dirs {
            let n = nb(p, d);
            if dist[n] < 0 && !m.wall[n] && !occ[n] {
                dist[n] = dist[p] + 1;
                q.push(n);
            }
        }
    }
    dist
}

// Returns Some(outcome), or None if abort was requested and an elf died.
fn fight(m: &Map, elf_power: i32, abort: bool) -> Option<i32> {
    let mut units: Vec<Unit> = Vec::new();
    for (i, &ch) in m.cells.iter().enumerate() {
        if ch == b'G' || ch == b'E' {
            units.push(Unit { p: i, t: ch, hp: 200 });
        }
    }
    let mut rounds = 0;
    loop {
        units.sort_by_key(|u| u.p);
        // identify units by their start-of-round index; dead ones are skipped
        for ui in 0..units.len() {
            if units[ui].hp <= 0 {
                continue;
            }
            let t = units[ui].t;
            if !units.iter().any(|e| e.hp > 0 && e.t != t) {
                let sum: i32 = units.iter().filter(|x| x.hp > 0).map(|x| x.hp).sum();
                return Some(rounds * sum);
            }
            let mut occ = vec![false; m.w * m.h];
            let mut in_range = vec![false; m.w * m.h];
            for x in units.iter().filter(|x| x.hp > 0) {
                occ[x.p] = true;
                if x.t != t {
                    for &d in &m.dirs {
                        in_range[nb(x.p, d)] = true;
                    }
                }
            }
            let up = units[ui].p;
            if !in_range[up] {
                let dist = bfs(m, &occ, up);
                let mut goal: Option<usize> = None;
                for i in 0..m.w * m.h {
                    if in_range[i] && dist[i] > 0 && goal.map_or(true, |g| dist[i] < dist[g]) {
                        goal = Some(i);
                    }
                }
                if let Some(g) = goal {
                    let back = bfs(m, &occ, g);
                    let mut step: Option<usize> = None;
                    for &d in &m.dirs {
                        let n = nb(up, d);
                        if back[n] >= 0 && step.map_or(true, |s| back[n] < back[s]) {
                            step = Some(n);
                        }
                    }
                    units[ui].p = step.unwrap();
                }
            }
            let up = units[ui].p;
            let mut target: Option<usize> = None;
            for (ei, e) in units.iter().enumerate() {
                if e.hp <= 0 || e.t == t || !m.dirs.iter().any(|&d| nb(up, d) == e.p) {
                    continue;
                }
                if target.map_or(true, |ti| e.hp < units[ti].hp || (e.hp == units[ti].hp && e.p < units[ti].p)) {
                    target = Some(ei);
                }
            }
            if let Some(ti) = target {
                units[ti].hp -= if t == b'E' { elf_power } else { 3 };
                if units[ti].hp <= 0 && units[ti].t == b'E' && abort {
                    return None;
                }
            }
        }
        units.retain(|u| u.hp > 0);
        rounds += 1;
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
    let (h, w) = (lines.len(), lines[0].len());
    let cells: Vec<u8> = lines.concat().into_bytes();
    let m = Map {
        w,
        h,
        dirs: [-(w as isize), -1, 1, w as isize],
        wall: cells.iter().map(|&c| c == b'#').collect(),
        cells,
    };
    println!("{}", fight(&m, 3, false).unwrap());
    let mut power = 4;
    loop {
        if let Some(out) = fight(&m, power, true) {
            println!("{}", out);
            return;
        }
        power += 1;
    }
}
