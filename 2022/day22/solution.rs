// Day 22: part 1 wraps within the flat map. Part 2 folds the net into a cube: BFS over the 50x50 faces rolling a 3D
// frame (normal, right, down) from face to face; leaving a face, the neighbour is the face whose normal equals the
// direction of travel, and the position along the shared edge is matched via the edge's 3D direction.
use std::collections::HashMap;
use std::fs;

type V = [i32; 3];
#[derive(Clone, Copy)]
struct Frame {
    n: V,
    r: V,
    d: V,
}

fn neg(v: V) -> V {
    [-v[0], -v[1], -v[2]]
}

fn vec_of(f: &Frame, k: usize) -> V {
    [f.r, f.d, neg(f.r), neg(f.d)][k]
}

const DR: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

struct World {
    grid: Vec<Vec<u8>>,
    h: i32,
    w: i32,
    n: i32,
    frames: HashMap<(i32, i32), Frame>,
}

impl World {
    fn inside(&self, r: i32, c: i32) -> bool {
        r >= 0 && r < self.h && c >= 0 && c < self.w && self.grid[r as usize][c as usize] != b' '
    }

    fn step_flat(&self, r: i32, c: i32, f: usize) -> (i32, i32, usize) {
        let (dr, dc) = DR[f];
        let (mut nr, mut nc) = (r + dr, c + dc);
        if !self.inside(nr, nc) {
            nr = r;
            nc = c;
            while self.inside(nr - dr, nc - dc) {
                nr -= dr;
                nc -= dc;
            }
        }
        (nr, nc, f)
    }

    fn step_cube(&self, r: i32, c: i32, f: usize) -> (i32, i32, usize) {
        let (nr, nc) = (r + DR[f].0, c + DR[f].1);
        if self.inside(nr, nc) {
            return (nr, nc, f);
        }
        let n = self.n;
        let fm = self.frames[&(r / n, c / n)];
        let travel = vec_of(&fm, f);
        let target = *self.frames.iter().find(|(_, g)| g.n == travel).unwrap().0;
        let gm = self.frames[&target];
        let nf = (0..4).find(|&k| vec_of(&gm, k) == neg(fm.n)).unwrap();
        let edge = [fm.r, neg(fm.r), fm.d, neg(fm.d)].into_iter().find(|&v| v != travel && v != neg(travel)).unwrap();
        let (lr, lc) = (r % n, c % n);
        let t = if edge == fm.r {
            lc
        } else if edge == neg(fm.r) {
            n - 1 - lc
        } else if edge == fm.d {
            lr
        } else {
            n - 1 - lr
        };
        let along_r = if edge == gm.d { t } else { n - 1 - t };
        let along_c = if edge == gm.r { t } else { n - 1 - t };
        let (rr, cc) = match nf {
            0 => (along_r, 0),
            2 => (along_r, n - 1),
            1 => (0, along_c),
            _ => (n - 1, along_c),
        };
        (target.0 * n + rr, target.1 * n + cc, nf)
    }

    fn walk(&self, moves: &[String], cube: bool) -> i32 {
        let (mut r, mut c, mut f) = (0i32, self.grid[0].iter().position(|&x| x == b'.').unwrap() as i32, 0usize);
        for tok in moves {
            match tok.as_str() {
                "L" => f = (f + 3) % 4,
                "R" => f = (f + 1) % 4,
                _ => {
                    for _ in 0..tok.parse::<i32>().unwrap() {
                        let (nr, nc, nf) = if cube { self.step_cube(r, c, f) } else { self.step_flat(r, c, f) };
                        if self.grid[nr as usize][nc as usize] == b'#' {
                            break;
                        }
                        r = nr;
                        c = nc;
                        f = nf;
                    }
                }
            }
        }
        1000 * (r + 1) + 4 * (c + 1) + f as i32
    }
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(p).unwrap();
    let lines: Vec<&str> = text.split('\n').collect();
    let sep = lines.iter().position(|l| l.is_empty()).unwrap();
    let w = lines[..sep].iter().map(|l| l.len()).max().unwrap();
    let grid: Vec<Vec<u8>> = lines[..sep].iter().map(|l| { let mut v = l.as_bytes().to_vec(); v.resize(w, b' '); v }).collect();
    let tiles = grid.iter().flatten().filter(|&&c| c != b' ').count();
    let n = ((tiles / 6) as f64).sqrt().round() as i32;
    let mut moves: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in lines[sep + 1].chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else {
            if !cur.is_empty() {
                moves.push(std::mem::take(&mut cur));
            }
            moves.push(ch.to_string());
        }
    }
    if !cur.is_empty() {
        moves.push(cur);
    }
    let mut world = World { h: grid.len() as i32, w: w as i32, n, grid, frames: HashMap::new() };
    let start = (0, world.grid[0].iter().position(|&x| x != b' ').unwrap() as i32 / n);
    world.frames.insert(start, Frame { n: [0, 0, 1], r: [1, 0, 0], d: [0, 1, 0] });
    let mut queue = vec![start];
    let mut h = 0;
    while h < queue.len() {
        let (fr, fc) = queue[h];
        h += 1;
        let f = world.frames[&(fr, fc)];
        let cands = [
            (0, 1, Frame { n: f.r, r: neg(f.n), d: f.d }),
            (0, -1, Frame { n: neg(f.r), r: f.n, d: f.d }),
            (1, 0, Frame { n: f.d, r: f.r, d: neg(f.n) }),
            (-1, 0, Frame { n: neg(f.d), r: f.r, d: f.n }),
        ];
        for (dr, dc, nw) in cands {
            let nb = (fr + dr, fc + dc);
            if !world.frames.contains_key(&nb) && nb.0 >= 0 && nb.1 >= 0 && nb.0 * n < world.h && nb.1 * n < world.w && world.grid[(nb.0 * n) as usize][(nb.1 * n) as usize] != b' ' {
                world.frames.insert(nb, nw);
                queue.push(nb);
            }
        }
    }
    println!("{}", world.walk(&moves, false));
    println!("{}", world.walk(&moves, true));
}
