// Straightforward assembunny interpreter; part 2 starts with register c = 1.
#[derive(Clone, Copy)]
struct Opd {
    v: i64,
    reg: bool,
}

fn operand(s: &str) -> Opd {
    let b = s.as_bytes()[0];
    if (b'a'..=b'd').contains(&b) {
        Opd { v: (b - b'a') as i64, reg: true }
    } else {
        Opd { v: s.parse().unwrap(), reg: false }
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<(String, Opd, Opd)> = text
        .trim()
        .lines()
        .map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            let y = if w.len() > 2 { operand(w[2]) } else { Opd { v: 0, reg: false } };
            (w[0].to_string(), operand(w[1]), y)
        })
        .collect();
    let run = |c0: i64| -> i64 {
        let mut r = [0i64, 0, c0, 0];
        let mut pc: i64 = 0;
        while pc >= 0 && (pc as usize) < prog.len() {
            let (op, x, y) = &prog[pc as usize];
            let get = |o: &Opd, r: &[i64; 4]| if o.reg { r[o.v as usize] } else { o.v };
            match op.as_str() {
                "cpy" => r[y.v as usize] = get(x, &r),
                "inc" => r[x.v as usize] += 1,
                "dec" => r[x.v as usize] -= 1,
                "jnz" => {
                    if get(x, &r) != 0 {
                        pc += get(y, &r);
                        continue;
                    }
                }
                _ => {}
            }
            pc += 1;
        }
        r[0]
    };
    println!("{}", run(0));
    println!("{}", run(1));
}
