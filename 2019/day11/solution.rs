// Intcode hull-painting robot: part 1 counts painted panels from a black start, part 2 starts on white and OCRs the painted panels.

use std::collections::HashMap;
use std::collections::VecDeque;

/// Intcode computer: `run` executes until halt or until it needs input that is not queued.
#[derive(Clone)]
struct Intcode {
    mem: Vec<i64>,
    ip: usize,
    rel: i64,
    inputs: VecDeque<i64>,
    outputs: Vec<i64>,
    halted: bool,
}

impl Intcode {
    fn new(prog: &[i64]) -> Self {
        Intcode { mem: prog.to_vec(), ip: 0, rel: 0, inputs: VecDeque::new(), outputs: vec![], halted: false }
    }

    /// Address of the n-th parameter (1-based) of the current instruction.
    fn addr(&mut self, n: usize) -> usize {
        let mode = self.mem[self.ip] / 10i64.pow(n as u32 + 1) % 10;
        let p = self.ip + n;
        let a = match mode {
            0 => self.mem[p] as usize,
            1 => p,
            _ => (self.mem[p] + self.rel) as usize,
        };
        if a >= self.mem.len() {
            self.mem.resize(a + 1, 0);
        }
        a
    }

    fn run(&mut self) {
        loop {
            let op = self.mem[self.ip] % 100;
            match op {
                99 => {
                    self.halted = true;
                    return;
                }
                1 | 2 | 7 | 8 => {
                    let (a, b, c) = (self.addr(1), self.addr(2), self.addr(3));
                    let (x, y) = (self.mem[a], self.mem[b]);
                    self.mem[c] = match op {
                        1 => x + y,
                        2 => x * y,
                        7 => (x < y) as i64,
                        _ => (x == y) as i64,
                    };
                    self.ip += 4;
                }
                3 => {
                    let Some(v) = self.inputs.pop_front() else { return };
                    let a = self.addr(1);
                    self.mem[a] = v;
                    self.ip += 2;
                }
                4 => {
                    let a = self.addr(1);
                    self.outputs.push(self.mem[a]);
                    self.ip += 2;
                }
                5 | 6 => {
                    let (a, b) = (self.addr(1), self.addr(2));
                    if (self.mem[a] != 0) == (op == 5) {
                        self.ip = self.mem[b] as usize;
                    } else {
                        self.ip += 3;
                    }
                }
                9 => {
                    let a = self.addr(1);
                    self.rel += self.mem[a];
                    self.ip += 2;
                }
                _ => panic!("bad opcode {} at {}", op, self.ip),
            }
        }
    }
}

const FONT: [(&str, char); 18] = [
    (".##.#..##..######..##..#", 'A'), ("###.#..####.#..##..####.", 'B'),
    (".##.#..##...#...#..#.##.", 'C'), ("#####...###.#...#...####", 'E'),
    ("#####...###.#...#...#...", 'F'), (".##.#..##...#.###..#.###", 'G'),
    ("#..##..######..##..##..#", 'H'), (".###..#...#...#...#..###", 'I'),
    ("..##...#...#...##..#.##.", 'J'), ("#..##.#.##..#.#.#.#.#..#", 'K'),
    ("#...#...#...#...#...####", 'L'), (".##.#..##..##..##..#.##.", 'O'),
    ("###.#..##..####.#...#...", 'P'), ("###.#..##..####.#.#.#..#", 'R'),
    (".####...#....##....####.", 'S'), ("#..##..##..##..##..#.##.", 'U'),
    ("#..##..#.#.#..#...#...#.", 'Y'), ("####...#..#..#..#...####", 'Z'),
];

/// Read 4x6 glyphs spaced 5 columns apart; '?' for unknown shapes.
fn ocr(rows: &[String]) -> String {
    let mut out = String::new();
    let mut x = 0;
    while x + 4 <= rows[0].len() {
        let key: String = rows.iter().map(|r| &r[x..x + 4]).collect();
        out.push(FONT.iter().find(|(k, _)| *k == key).map_or('?', |&(_, c)| c));
        x += 5;
    }
    out
}

/// Run the robot; return the color of every panel it painted.
fn paint(prog: &[i64], start_color: i64) -> HashMap<(i32, i32), i64> {
    let mut cpu = Intcode::new(prog);
    let mut panels = HashMap::new();
    let (mut x, mut y, mut dx, mut dy) = (0, 0, 0, -1);
    let mut color = start_color;
    loop {
        cpu.inputs.push_back(color);
        cpu.run();
        if cpu.outputs.is_empty() {
            return panels;
        }
        let (paint_color, turn) = (cpu.outputs[0], cpu.outputs[1]);
        cpu.outputs.clear();
        panels.insert((x, y), paint_color);
        (dx, dy) = if turn == 0 { (dy, -dx) } else { (-dy, dx) }; // turn left / right (y grows downward)
        x += dx;
        y += dy;
        color = *panels.get(&(x, y)).unwrap_or(&0);
        if cpu.halted {
            return panels;
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<i64> = text.trim().split(',').map(|s| s.parse().unwrap()).collect();
    println!("{}", paint(&prog, 0).len());
    let panels = paint(&prog, 1);
    let white: Vec<&(i32, i32)> = panels.iter().filter(|(_, &c)| c == 1).map(|(p, _)| p).collect();
    let x0 = white.iter().map(|p| p.0).min().unwrap();
    let x1 = white.iter().map(|p| p.0).max().unwrap();
    let y0 = white.iter().map(|p| p.1).min().unwrap();
    let y1 = white.iter().map(|p| p.1).max().unwrap();
    let width = (x1 - x0 + 5) / 5 * 5;
    let rows: Vec<String> = (y0..=y1)
        .map(|y| (x0..x0 + width).map(|x| if panels.get(&(x, y)) == Some(&1) { '#' } else { '.' }).collect())
        .collect();
    println!("{}", ocr(&rows));
}
