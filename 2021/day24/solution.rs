// The program is 14 near-identical blocks: "div z 1" blocks push (digit index, add-y constant), "div z 26" blocks pop
// and force digit[j] = digit[i] + push_const + check_const. Solve each pair independently for max and min.
fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = data.trim().lines().collect();
    let arg = |n: usize| -> i32 { lines[n].split_whitespace().nth(2).unwrap().parse().unwrap() };
    let mut stack: Vec<(usize, i32)> = Vec::new();
    let (mut hi, mut lo) = ([0i32; 14], [0i32; 14]);
    for k in 0..14 {
        let (div, check, c) = (arg(18 * k + 4), arg(18 * k + 5), arg(18 * k + 15));
        if div == 1 {
            stack.push((k, c));
            continue;
        }
        let (i, pc) = stack.pop().unwrap();
        let d = pc + check; // digit[k] = digit[i] + d
        hi[i] = 9.min(9 - d);
        hi[k] = hi[i] + d;
        lo[i] = 1.max(1 - d);
        lo[k] = lo[i] + d;
    }
    let show = |v: &[i32; 14]| v.iter().map(|d| d.to_string()).collect::<String>();
    println!("{}", show(&hi));
    println!("{}", show(&lo));
}
