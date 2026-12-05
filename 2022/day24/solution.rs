// Day 24: BFS by minute over the set of reachable cells; a cell is blocked at time t if a blizzard that started in
// its row/column has wrapped onto it (checked with modular arithmetic). Part 2 = start->end->start->end.
use std::collections::HashSet;
use std::fs;

type P = (i32, i32);

struct Map {
    g: Vec<Vec<u8>>,
    h: i32,
    w: i32,
    start: P,
    end: P,
}

impl Map {
    fn free(&self, r: i32, c: i32, t: i32) -> bool {
        if (r, c) == self.start || (r, c) == self.end {
            return true;
        }
        if r < 1 || r > self.h || c < 1 || c > self.w {
            return false;
        }
        let (i, j) = (r - 1, c - 1);
        let at = |rr: i32, cc: i32| self.g[rr as usize][cc as usize];
        at(r, 1 + (j - t).rem_euclid(self.w)) != b'>'
            && at(r, 1 + (j + t).rem_euclid(self.w)) != b'<'
            && at(1 + (i + t).rem_euclid(self.h), c) != b'^'
            && at(1 + (i - t).rem_euclid(self.h), c) != b'v'
    }

    fn trip(&self, a: P, b: P, mut t: i32) -> i32 {
        let mut cur: HashSet<P> = HashSet::new();
        cur.insert(a);
        while !cur.contains(&b) {
            t += 1;
            let mut next = HashSet::new();
            for &(r, c) in &cur {
                for (dr, dc) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if self.free(r + dr, c + dc, t) {
                        next.insert((r + dr, c + dc));
                    }
                }
            }
            cur = next;
        }
        t
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(path).unwrap();
    let g: Vec<Vec<u8>> = text.lines().filter(|l| !l.is_empty()).map(|l| l.as_bytes().to_vec()).collect();
    let (h, w) = (g.len() as i32 - 2, g[0].len() as i32 - 2);
    let start = (0, g[0].iter().position(|&x| x == b'.').unwrap() as i32);
    let end = (h + 1, g[g.len() - 1].iter().position(|&x| x == b'.').unwrap() as i32);
    let m = Map { g, h, w, start, end };
    let t1 = m.trip(start, end, 0);
    println!("{}", t1);
    let back = m.trip(end, start, t1);
    println!("{}", m.trip(start, end, back));
}
