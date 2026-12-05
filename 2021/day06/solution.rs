// Keep a histogram of fish by timer (0..8); each day timer-0 fish reset to 6 and spawn an equal number of 8s.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut t = [0u64; 9];
    for x in text.trim().split(',') {
        t[x.parse::<usize>().unwrap()] += 1;
    }
    let after = |days: usize| -> u64 {
        let mut c = t;
        for _ in 0..days {
            let z = c[0];
            c.rotate_left(1);
            c[6] += z;
        }
        c.iter().sum()
    };
    println!("{}", after(80));
    println!("{}", after(256));
}
