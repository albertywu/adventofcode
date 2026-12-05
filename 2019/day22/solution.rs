// Day 22: every shuffle is a linear map x -> a*x + b (mod n) on card positions, and maps compose.
// Part 2 raises the map to the k-th power in closed form and inverts it (n is prime).
fn powmod(mut b: u128, mut e: u128, n: u128) -> u128 {
    let mut r = 1;
    b %= n;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % n;
        }
        b = b * b % n;
        e >>= 1;
    }
    r
}

fn inv(x: u128, n: u128) -> u128 {
    powmod(x, n - 2, n) // n is prime
}

// Returns (a, b) with position' = a*position + b (mod n).
fn shuffle(lines: &[&str], n: u128) -> (u128, u128) {
    let (mut a, mut b) = (1u128, 0u128);
    for line in lines {
        let arg: i128 = line.split(' ').last().unwrap().parse().unwrap_or(0);
        let (ma, mb) = if line.starts_with("deal into") {
            (n - 1, n - 1)
        } else if line.starts_with("cut") {
            (1, (-arg).rem_euclid(n as i128) as u128)
        } else {
            (arg as u128 % n, 0)
        };
        // apply the new map after the existing one
        a = ma * a % n;
        b = (ma * b + mb) % n;
    }
    (a, b)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.trim().lines().collect();
    let (a, b) = shuffle(&lines, 10007);
    println!("{}", (a * 2019 + b) % 10007);

    let (m, k) = (119315717514047u128, 101741582076661u128);
    let (a, b) = shuffle(&lines, m);
    let ak = powmod(a, k, m);
    let bk = b * (ak + m - 1) % m * inv(a + m - 1, m) % m; // b * (a^k - 1) / (a - 1)
    // card c with a^k*c + bk == 2020
    println!("{}", (2020 + m - bk) % m * inv(ak, m) % m);
}
