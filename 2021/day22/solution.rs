// Signed cuboids: each new cuboid cancels its overlap with every existing one (inclusion-exclusion), then adds itself if "on".
type Cube = [i64; 6]; // x0, x1, y0, y1, z0, z1 inclusive

fn run(steps: &[(bool, Cube)]) -> i64 {
    let mut cubes: Vec<(i64, Cube)> = Vec::new();
    for &(on, b) in steps {
        let mut added = Vec::new();
        for &(sign, c) in &cubes {
            let mut o = [0i64; 6];
            for i in (0..6).step_by(2) {
                o[i] = b[i].max(c[i]);
                o[i + 1] = b[i + 1].min(c[i + 1]);
            }
            if o[0] <= o[1] && o[2] <= o[3] && o[4] <= o[5] {
                added.push((-sign, o));
            }
        }
        if on {
            added.push((1, b));
        }
        cubes.extend(added);
    }
    cubes.iter().map(|&(s, c)| s * (c[1] - c[0] + 1) * (c[3] - c[2] + 1) * (c[5] - c[4] + 1)).sum()
}

fn numbers(line: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in line.chars().chain(" ".chars()) {
        if c.is_ascii_digit() || (c == '-' && cur.is_empty()) {
            cur.push(c);
        } else if !cur.is_empty() {
            if let Ok(v) = cur.parse() {
                out.push(v);
            }
            cur.clear();
        }
    }
    out
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let (mut steps, mut init) = (Vec::new(), Vec::new());
    for l in data.lines().filter(|l| !l.is_empty()) {
        let v = numbers(l);
        let b: Cube = [v[0], v[1], v[2], v[3], v[4], v[5]];
        let on = l.starts_with("on");
        steps.push((on, b));
        let mut c = b;
        for i in (0..6).step_by(2) {
            c[i] = c[i].max(-50);
            c[i + 1] = c[i + 1].min(50);
        }
        if c[0] <= c[1] && c[2] <= c[3] && c[4] <= c[5] {
            init.push((on, c));
        }
    }
    println!("{}", run(&init));
    println!("{}", run(&steps));
}
