//! The workshop is self-similar: a block of level k is a template grid of level k-1
//! blocks, and a level-0 block is a mundane room with one doorway in the middle of each side.
//! In this input, along every side of every template only the middle sub-block's outward
//! doorway connects to anything inside its block, so every block behaves like a room with
//! four central doorways. Summarise a block by the 4x4 shortest distances between its
//! doorways (Dijkstra over the template grid of sub-block summaries, 1 step between
//! neighbouring blocks) and build up level by level. The workshop is room T after 8
//! expansions plus the mundane step: level 9. Day 12 part 2 is the free final star.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::env;
use std::fs;

const LEVELS: usize = 9;
const INF: i64 = i64::MAX / 4;
// Sides in order U, L, D, R: (dr, dc, opposite side).
const STEP: [(i64, i64, usize); 4] = [(-1, 0, 2), (0, -1, 3), (1, 0, 0), (0, 1, 1)];

type Summary = [[i64; 4]; 4];

struct Room {
    template: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

fn parse(path: &str) -> HashMap<u8, Room> {
    let text = fs::read_to_string(path).expect("read input");
    let mut rooms = HashMap::new();
    for part in text.split("Room \"").skip(1) {
        let name = part.as_bytes()[0];
        let body = &part[part.find('\n').unwrap()..];
        let blocks: Vec<Vec<Vec<u8>>> = body
            .trim()
            .split("\n\n")
            .map(|b| b.lines().map(|l| l.as_bytes().to_vec()).collect())
            .collect();
        rooms.insert(name, Room { template: blocks[0].clone(), mundane: blocks[1].clone() });
    }
    rooms
}

fn side_cell(n: usize, side: usize, i: usize) -> (usize, usize) {
    match side {
        0 => (0, i),
        1 => (i, 0),
        2 => (n - 1, i),
        _ => (i, n - 1),
    }
}

/// 4x4 doorway distances inside one mundane room (BFS from each doorway).
fn mundane_summary(g: &[Vec<u8>]) -> Summary {
    let n = g.len();
    let door: Vec<(usize, usize)> = (0..4)
        .map(|s| {
            let open: Vec<(usize, usize)> =
                (0..n).map(|i| side_cell(n, s, i)).filter(|&(r, c)| g[r][c] == b'.').collect();
            assert_eq!(open.len(), 1, "expected one doorway per side");
            open[0]
        })
        .collect();
    let mut out = [[INF; 4]; 4];
    for a in 0..4 {
        let mut dist = HashMap::from([(door[a], 0i64)]);
        let mut q = VecDeque::from([door[a]]);
        while let Some((r, c)) = q.pop_front() {
            let d = dist[&(r, c)];
            for (dr, dc, _) in STEP {
                let (nr, nc) = (r as i64 + dr, c as i64 + dc);
                if nr < 0 || nc < 0 || nr as usize >= n || nc as usize >= n {
                    continue;
                }
                let p = (nr as usize, nc as usize);
                if g[p.0][p.1] == b'.' && !dist.contains_key(&p) {
                    dist.insert(p, d + 1);
                    q.push_back(p);
                }
            }
        }
        for b in 0..4 {
            if let Some(&d) = dist.get(&door[b]) {
                out[a][b] = d;
            }
        }
    }
    out
}

fn live(s: &Summary, side: usize) -> bool {
    (0..4).any(|b| b != side && s[side][b] < INF)
}

fn next_level(rooms: &HashMap<u8, Room>, prev: &HashMap<u8, Summary>) -> HashMap<u8, Summary> {
    let mut out = HashMap::new();
    for (&name, room) in rooms {
        let tpl = &room.template;
        let n = tpl.len();
        let mid = n / 2;
        for side in 0..4 {
            // only the middle doorway of each side may lead inside
            for i in (0..n).filter(|&i| i != mid) {
                let (r, c) = side_cell(n, side, i);
                assert!(!live(&prev[&tpl[r][c]], side), "a non-middle doorway is open; this method does not apply");
            }
        }
        let port: Vec<(usize, usize, usize)> = (0..4).map(|s| {
            let (r, c) = side_cell(n, s, mid);
            (r, c, s)
        }).collect();
        let mut res = [[INF; 4]; 4];
        for a in 0..4 {
            let mut dist: HashMap<(usize, usize, usize), i64> = HashMap::from([(port[a], 0)]);
            let mut pq = BinaryHeap::from([Reverse((0i64, port[a]))]);
            while let Some(Reverse((d, (r, c, s)))) = pq.pop() {
                if d > dist[&(r, c, s)] {
                    continue;
                }
                let m = prev[&tpl[r][c]][s];
                let mut moves: Vec<((usize, usize, usize), i64)> =
                    (0..4).filter(|&b| b != s && m[b] < INF).map(|b| ((r, c, b), m[b])).collect();
                let (dr, dc, back) = STEP[s];
                let (nr, nc) = (r as i64 + dr, c as i64 + dc);
                if nr >= 0 && nc >= 0 && (nr as usize) < n && (nc as usize) < n {
                    moves.push(((nr as usize, nc as usize, back), 1));
                }
                for (v, w) in moves {
                    if d + w < *dist.get(&v).unwrap_or(&INF) {
                        dist.insert(v, d + w);
                        pq.push(Reverse((d + w, v)));
                    }
                }
            }
            for b in 0..4 {
                if let Some(&d) = dist.get(&port[b]) {
                    res[a][b] = d;
                }
            }
        }
        out.insert(name, res);
    }
    out
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let rooms = parse(args.get(1).map(String::as_str).unwrap_or("input.txt"));
    let mut summary: HashMap<u8, Summary> = rooms.iter().map(|(&k, r)| (k, mundane_summary(&r.mundane))).collect();
    for _ in 0..LEVELS {
        summary = next_level(&rooms, &summary);
    }
    println!("{}", summary[&b'T'][1][3]); // L -> R
    println!("*");
}
