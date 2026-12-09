//! Every non-# tile is a trace with exactly two connections. Model each pair of
//! neighbouring trace tiles as an edge that is on, off or unknown, and propagate:
//!   - a tile with two on edges turns its other edges off;
//!   - a tile whose on + unknown edges number exactly two turns them all on.
//! A tile's shape is known once all its edges are known.
//! Part 1 uses only those rules. Part 2 also needs one closed loop through every tile:
//! an edge joining the two ends of the same path is off unless it closes the full
//! loop. If propagation stalls, branch on an edge (undoing through a trail).
use std::collections::HashMap;
use std::env;
use std::fs;

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

fn shape(ch: u8) -> Option<u8> {
    match ch {
        b'|' => Some(UP | DOWN),
        b'-' => Some(LEFT | RIGHT),
        b'F' => Some(DOWN | RIGHT),
        b'7' => Some(DOWN | LEFT),
        b'L' => Some(UP | RIGHT),
        b'J' => Some(UP | LEFT),
        _ => None,
    }
}

fn cost(mask: u8) -> i64 {
    match mask {
        m if m == UP | DOWN => 2,
        m if m == LEFT | RIGHT => 3,
        m if m == DOWN | RIGHT => 5,
        m if m == DOWN | LEFT => 7,
        m if m == UP | RIGHT => 11,
        m if m == UP | LEFT => 13,
        _ => panic!("not a trace shape: {}", mask),
    }
}

struct Contradiction;

enum Undo {
    Edge(usize),
    On,
    End(usize, usize),
}

struct Board {
    looped: bool,
    n: usize,
    on: usize,
    pos: Vec<(usize, usize)>,
    eu: Vec<usize>,
    ev: Vec<usize>,
    edir: Vec<u8>,
    inc: Vec<Vec<usize>>,
    state: Vec<i8>,
    end: Vec<usize>, // for a path endpoint: the other endpoint
    trail: Vec<Undo>,
    queue: Vec<usize>,
}

impl Board {
    fn new(grid: &[&[u8]], looped: bool) -> Result<Board, Contradiction> {
        let mut cid = HashMap::new();
        let mut pos = Vec::new();
        for (r, row) in grid.iter().enumerate() {
            for (c, &ch) in row.iter().enumerate() {
                if ch != b'#' {
                    cid.insert((r, c), pos.len());
                    pos.push((r, c));
                }
            }
        }
        let n = pos.len();
        let (mut eu, mut ev, mut edir) = (Vec::new(), Vec::new(), Vec::new());
        let mut inc = vec![Vec::new(); n];
        for (i, &(r, c)) in pos.iter().enumerate() {
            for (d, rr, cc) in [(RIGHT, r, c + 1), (DOWN, r + 1, c)] {
                if let Some(&j) = cid.get(&(rr, cc)) {
                    let e = eu.len();
                    eu.push(i);
                    ev.push(j);
                    edir.push(d);
                    inc[i].push(e);
                    inc[j].push(e);
                }
            }
        }
        let edges = eu.len();
        let mut b = Board {
            looped, n, on: 0, pos, eu, ev, edir, inc,
            state: vec![-1; edges], end: (0..n).collect(), trail: Vec::new(), queue: Vec::new(),
        };
        for i in 0..n {
            let (r, c) = b.pos[i];
            if let Some(m) = shape(grid[r][c]) {
                let mut have = 0;
                for k in 0..b.inc[i].len() {
                    let e = b.inc[i][k];
                    let d = b.direction(e, i);
                    have |= d;
                    b.set(e, if m & d != 0 { 1 } else { 0 })?;
                }
                if m & !have != 0 {
                    return Err(Contradiction); // fixed tile points at an obstruction
                }
            }
            b.queue.push(i);
        }
        b.propagate()?;
        Ok(b)
    }

    fn direction(&self, e: usize, x: usize) -> u8 {
        if x == self.eu[e] {
            self.edir[e]
        } else if self.edir[e] == RIGHT {
            LEFT
        } else {
            UP
        }
    }

    fn set(&mut self, e: usize, val: i8) -> Result<(), Contradiction> {
        if self.state[e] == val {
            return Ok(());
        }
        if self.state[e] != -1 {
            return Err(Contradiction);
        }
        self.state[e] = val;
        self.trail.push(Undo::Edge(e));
        let (u, v) = (self.eu[e], self.ev[e]);
        if val == 1 {
            self.on += 1;
            self.trail.push(Undo::On);
            if self.looped {
                let (a, b) = (self.end[u], self.end[v]);
                if a == v {
                    // this edge closes a loop: it must be the whole board
                    if self.on != self.n {
                        return Err(Contradiction);
                    }
                } else {
                    self.trail.push(Undo::End(a, self.end[a]));
                    self.trail.push(Undo::End(b, self.end[b]));
                    self.end[a] = b;
                    self.end[b] = a;
                    if self.on + 1 != self.n {
                        // joining a and b now would close a short loop
                        for k in 0..self.inc[a].len() {
                            let f = self.inc[a][k];
                            if self.state[f] == -1 && (self.eu[f] == b || self.ev[f] == b) {
                                self.set(f, 0)?;
                            }
                        }
                    }
                }
            }
        }
        self.queue.push(u);
        self.queue.push(v);
        Ok(())
    }

    fn propagate(&mut self) -> Result<(), Contradiction> {
        while let Some(x) = self.queue.pop() {
            let on = self.inc[x].iter().filter(|&&e| self.state[e] == 1).count();
            let unknown = self.inc[x].iter().filter(|&&e| self.state[e] == -1).count();
            if on > 2 || on + unknown < 2 {
                return Err(Contradiction);
            }
            if unknown > 0 && (on == 2 || on + unknown == 2) {
                let val = if on == 2 { 0 } else { 1 };
                for k in 0..self.inc[x].len() {
                    let e = self.inc[x][k];
                    if self.state[e] == -1 {
                        self.set(e, val)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn undo(&mut self, mark: usize) {
        self.queue.clear();
        while self.trail.len() > mark {
            match self.trail.pop().unwrap() {
                Undo::Edge(e) => self.state[e] = -1,
                Undo::On => self.on -= 1,
                Undo::End(a, b) => self.end[a] = b,
            }
        }
    }

    /// Depth-first search over unknown edges until every tile has its two edges.
    fn search(&mut self) -> bool {
        let e = match self.state.iter().position(|&s| s == -1) {
            None => return self.on == self.n,
            Some(e) => e,
        };
        for val in [1, 0] {
            let mark = self.trail.len();
            if self.set(e, val).is_ok() && self.propagate().is_ok() && self.search() {
                return true;
            }
            self.undo(mark);
        }
        false
    }

    fn print_time(&self) -> i64 {
        let mut total = 0;
        for (i, &(r, c)) in self.pos.iter().enumerate() {
            if self.inc[i].iter().all(|&e| self.state[e] != -1) {
                let mask = self.inc[i].iter().filter(|&&e| self.state[e] == 1).fold(0, |m, &e| m | self.direction(e, i));
                total += cost(mask) * (1 + r as i64 + 1000 * c as i64);
            }
        }
        total
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let text = fs::read_to_string(args.get(1).map(String::as_str).unwrap_or("input.txt")).expect("read input");
    let grid: Vec<&[u8]> = text.lines().filter(|l| !l.is_empty()).map(|l| l.as_bytes()).collect();
    let part1 = Board::new(&grid, false).ok().expect("contradiction in part 1");
    println!("{}", part1.print_time());
    let mut full = Board::new(&grid, true).ok().expect("contradiction in part 2");
    assert!(full.search(), "no single loop");
    println!("{}", full.print_time());
}
