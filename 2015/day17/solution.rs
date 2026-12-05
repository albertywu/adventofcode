// Eggnog: DP over (containers used, total liters); part 2 counts those using the fewest containers.
fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let sizes: Vec<usize> = text.split_whitespace().map(|x| x.parse().unwrap()).collect();
    const N: usize = 150;
    let n = sizes.len();
    let mut ways = vec![[0u64; N + 1]; n + 1];
    ways[0][0] = 1;
    for &c in &sizes {
        for k in (0..n).rev() {
            for s in (0..=N - c).rev() {
                ways[k + 1][s + c] += ways[k][s];
            }
        }
    }
    println!("{}", ways.iter().map(|w| w[N]).sum::<u64>());
    println!("{}", ways.iter().map(|w| w[N]).find(|&x| x > 0).unwrap());
}
