// Per keypad move, try horizontal-first and vertical-first (skipping the gap); memoised cost over N directional layers.
use std::collections::HashMap;

type Pos = (i32, i32);

fn mk(rows: &[&str]) -> HashMap<u8, Pos> {
    let mut m = HashMap::new();
    for (r, row) in rows.iter().enumerate() {
        for (i, c) in row.bytes().enumerate() {
            m.insert(c, (r as i32, i as i32));
        }
    }
    m
}

fn moves(pad: &HashMap<u8, Pos>, a: u8, b: u8) -> Vec<String> {
    let (p1, p2, gap) = (pad[&a], pad[&b], pad[&b' ']);
    let v = (if p2.0 > p1.0 { "v" } else { "^" }).repeat((p2.0 - p1.0).unsigned_abs() as usize);
    let h = (if p2.1 > p1.1 { ">" } else { "<" }).repeat((p2.1 - p1.1).unsigned_abs() as usize);
    let mut out = Vec::new();
    if !(p1.0 == gap.0 && p2.1 == gap.1) {
        out.push(format!("{}{}A", h, v));
    }
    if !(p2.0 == gap.0 && p1.1 == gap.1) && v != "" && h != "" {
        out.push(format!("{}{}A", v, h));
    }
    out
}

struct Ctx {
    dir: HashMap<u8, Pos>,
    memo: HashMap<(String, u32), u64>,
}

fn best(ctx: &mut Ctx, pad_is_num: Option<&HashMap<u8, Pos>>, seq: &str, depth: u32) -> u64 {
    let s: Vec<u8> = std::iter::once(b'A').chain(seq.bytes()).collect();
    let mut t = 0;
    for i in 0..seq.len() {
        let cands = match pad_is_num {
            Some(p) => moves(p, s[i], s[i + 1]),
            None => moves(&ctx.dir.clone(), s[i], s[i + 1]),
        };
        let mut b = u64::MAX;
        for m in cands {
            b = b.min(cost(ctx, &m, depth));
        }
        t += b;
    }
    t
}

fn cost(ctx: &mut Ctx, seq: &str, depth: u32) -> u64 {
    if depth == 0 {
        return seq.len() as u64;
    }
    if let Some(&v) = ctx.memo.get(&(seq.to_string(), depth)) {
        return v;
    }
    let v = best(ctx, None, seq, depth - 1);
    ctx.memo.insert((seq.to_string(), depth), v);
    v
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = std::fs::read_to_string(path).unwrap();
    let num = mk(&["789", "456", "123", " 0A"]);
    let mut ctx = Ctx { dir: mk(&[" ^A", "<v>"]), memo: HashMap::new() };
    for robots in [2u32, 25] {
        let mut total = 0u64;
        for code in text.split_whitespace() {
            let n = best(&mut ctx, Some(&num), code, robots);
            total += n * code[..code.len() - 1].parse::<u64>().unwrap();
        }
        println!("{}", total);
    }
}
