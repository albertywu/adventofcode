// Dijkstra over burrow states (hallway + 4 room stacks). Moves: room top -> hallway stop, or hallway -> its own room
// (only when that room holds no strangers); entering a room is always taken greedily since it is never worse.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

const COST: [usize; 4] = [1, 10, 100, 1000];
const DOORS: [usize; 4] = [2, 4, 6, 8];
const STOPS: [usize; 7] = [0, 1, 3, 5, 7, 9, 10];

// Unused room slots stay zero so equal states compare equal.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct State {
    hall: [i8; 11], // -1 empty
    rooms: [[i8; 4]; 4], // listed bottom -> top
    n: [usize; 4],
}

fn solve(start: State, depth: usize) -> usize {
    let mut best: HashMap<State, usize> = HashMap::new();
    best.insert(start, 0);
    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0usize, start)));
    while let Some(Reverse((c, s))) = pq.pop() {
        if best[&s] < c {
            continue;
        }
        let done = (0..4).all(|r| s.n[r] == depth && (0..depth).all(|k| s.rooms[r][k] == r as i8));
        if done {
            return c;
        }
        let mut nxt: Vec<(usize, State)> = Vec::new();
        for i in 0..11 {
            if s.hall[i] < 0 {
                continue;
            }
            let t = s.hall[i] as usize;
            if (0..s.n[t]).any(|k| s.rooms[t][k] != t as i8) {
                continue;
            }
            let (lo, hi) = (i.min(DOORS[t]), i.max(DOORS[t]));
            if (lo..=hi).any(|k| k != i && s.hall[k] >= 0) {
                continue;
            }
            let mut ns = s;
            ns.hall[i] = -1;
            ns.rooms[t][ns.n[t]] = t as i8;
            ns.n[t] += 1;
            nxt = vec![(c + (hi - lo + depth - s.n[t]) * COST[t], ns)];
            break;
        }
        if nxt.is_empty() {
            for r in 0..4 {
                let n = s.n[r];
                if n == 0 || (0..n).all(|k| s.rooms[r][k] == r as i8) {
                    continue;
                }
                let t = s.rooms[r][n - 1];
                for &j in &STOPS {
                    let (lo, hi) = (j.min(DOORS[r]), j.max(DOORS[r]));
                    if (lo..=hi).any(|k| s.hall[k] >= 0) {
                        continue;
                    }
                    let mut ns = s;
                    ns.hall[j] = t;
                    ns.rooms[r][n - 1] = 0;
                    ns.n[r] -= 1;
                    nxt.push((c + (hi - lo + depth - n + 1) * COST[t as usize], ns));
                }
            }
        }
        for (nc, ns) in nxt {
            if best.get(&ns).map_or(true, |&b| nc < b) {
                best.insert(ns, nc);
                pq.push(Reverse((nc, ns)));
            }
        }
    }
    0
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = data.lines().collect();
    let mut rows = [[0i8; 4]; 2];
    for n in 0..2 {
        for (i, &x) in DOORS.iter().enumerate() {
            rows[n][i] = (lines[2 + n].as_bytes()[x + 1] - b'A') as i8;
        }
    }
    let extra: [[i8; 2]; 4] = [[3, 3], [2, 1], [1, 0], [0, 2]];
    let mut s2 = State { hall: [-1; 11], rooms: [[0; 4]; 4], n: [2; 4] };
    let mut s4 = State { hall: [-1; 11], rooms: [[0; 4]; 4], n: [4; 4] };
    for i in 0..4 {
        s2.rooms[i][0] = rows[1][i];
        s2.rooms[i][1] = rows[0][i];
        s4.rooms[i] = [rows[1][i], extra[i][1], extra[i][0], rows[0][i]];
    }
    println!("{}", solve(s2, 2));
    println!("{}", solve(s4, 4));
}
