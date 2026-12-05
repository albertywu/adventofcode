// Paint every claim onto a 1000x1000 grid counting coverage; part 2 is the claim whose cells are all covered once.
use std::env;
use std::fs;

fn nums(line: &str) -> Vec<usize> {
    line.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let claims: Vec<Vec<usize>> = text.lines().filter(|l| !l.is_empty()).map(nums).collect();
    const N: usize = 1000;
    let mut grid = vec![0u32; N * N];
    for c in &claims {
        for i in c[2]..c[2] + c[4] {
            for j in c[1]..c[1] + c[3] {
                grid[i * N + j] += 1;
            }
        }
    }
    println!("{}", grid.iter().filter(|&&v| v > 1).count());
    for c in &claims {
        let ok = (c[2]..c[2] + c[4]).all(|i| (c[1]..c[1] + c[3]).all(|j| grid[i * N + j] == 1));
        if ok {
            println!("{}", c[0]);
            break;
        }
    }
}
