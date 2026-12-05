// Part 1: circular linked list, each elf unlinks its neighbour. Part 2: the victim is "across"; keep a pointer
// to the node before it, which advances one step only when the circle size is odd.
fn ring(n: usize) -> Vec<usize> {
    (0..n).map(|i| (i + 1) % n).collect()
}

fn part1(n: usize) -> usize {
    let mut nxt = ring(n);
    let mut cur = 0;
    while nxt[cur] != cur {
        nxt[cur] = nxt[nxt[cur]];
        cur = nxt[cur];
    }
    cur + 1
}

fn part2(n: usize) -> usize {
    if n == 1 {
        return 1;
    }
    let mut nxt = ring(n);
    let (mut cur, mut pre) = (0, n / 2 - 1);
    for size in (2..=n).rev() {
        nxt[pre] = nxt[nxt[pre]];
        if size % 2 == 1 {
            pre = nxt[pre];
        }
        cur = nxt[cur];
    }
    cur + 1
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let n: usize = std::fs::read_to_string(path).unwrap().trim().parse().unwrap();
    println!("{}", part1(n));
    println!("{}", part2(n));
}
