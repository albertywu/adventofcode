// Intcode (add/mul/halt); part 2 searches noun/verb in 0..99 for the target output.
fn run(prog: &[usize], noun: usize, verb: usize) -> usize {
    let mut m = prog.to_vec();
    m[1] = noun;
    m[2] = verb;
    let mut ip = 0;
    while m[ip] != 99 {
        let (a, b, c) = (m[ip + 1], m[ip + 2], m[ip + 3]);
        m[c] = if m[ip] == 1 { m[a] + m[b] } else { m[a] * m[b] };
        ip += 4;
    }
    m[0]
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let prog: Vec<usize> = text.trim().split(',').map(|s| s.parse().unwrap()).collect();
    println!("{}", run(&prog, 12, 2));
    for n in 0..100 {
        for v in 0..100 {
            if run(&prog, n, v) == 19690720 {
                println!("{}", 100 * n + v);
                return;
            }
        }
    }
}
