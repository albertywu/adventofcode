// Snailfish numbers as a flat list of (value, depth); explode/split act on the list, magnitude collapses deepest pairs.
type Num = Vec<(u32, u32)>;

fn parse(line: &str) -> Num {
    let mut out = Vec::new();
    let mut depth = 0;
    for c in line.chars() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            c if c.is_ascii_digit() => out.push((c.to_digit(10).unwrap(), depth)),
            _ => {}
        }
    }
    out
}

fn reduce(n: &mut Num) {
    loop {
        if let Some(i) = n.iter().position(|&(_, d)| d > 4) {
            let (v, d) = n[i];
            if i > 0 {
                n[i - 1].0 += v;
            }
            if i + 2 < n.len() {
                n[i + 2].0 += n[i + 1].0;
            }
            n[i] = (0, d - 1);
            n.remove(i + 1);
        } else if let Some(i) = n.iter().position(|&(v, _)| v >= 10) {
            let (v, d) = n[i];
            n[i] = (v / 2, d + 1);
            n.insert(i + 1, (v - v / 2, d + 1));
        } else {
            return;
        }
    }
}

fn add(a: &Num, b: &Num) -> Num {
    let mut n: Num = a.iter().chain(b.iter()).map(|&(v, d)| (v, d + 1)).collect();
    reduce(&mut n);
    n
}

fn magnitude(num: &Num) -> u32 {
    let mut n = num.clone();
    while n.len() > 1 {
        let i = (0..n.len() - 1).find(|&i| n[i].1 == n[i + 1].1).unwrap();
        n[i] = (3 * n[i].0 + 2 * n[i + 1].0, n[i].1 - 1);
        n.remove(i + 1);
    }
    n[0].0
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let nums: Vec<Num> = data.lines().filter(|l| !l.is_empty()).map(parse).collect();
    let mut total = nums[0].clone();
    for x in &nums[1..] {
        total = add(&total, x);
    }
    println!("{}", magnitude(&total));
    let mut best = 0;
    for i in 0..nums.len() {
        for j in 0..nums.len() {
            if i != j {
                best = best.max(magnitude(&add(&nums[i], &nums[j])));
            }
        }
    }
    println!("{}", best);
}
