// Day 16: part 1 simulates FFT directly (prefix sums per phase); part 2's offset is in the second half, where each
// output digit is just the suffix sum of the digits after it, so only the tail from the offset is computed.
fn fft(d: &[i64]) -> Vec<i64> {
    let n = d.len();
    let mut pre = vec![0i64; n + 1];
    for i in 0..n {
        pre[i + 1] = pre[i] + d[i];
    }
    (0..n)
        .map(|i| {
            let (mut s, mut sign, mut k) = (0i64, 1i64, i);
            while k < n {
                s += sign * (pre[(k + i + 1).min(n)] - pre[k]);
                sign = -sign;
                k += 2 * (i + 1);
            }
            s.abs() % 10
        })
        .collect()
}

fn digits_str(d: &[i64]) -> String {
    d.iter().take(8).map(|x| x.to_string()).collect()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let text = text.trim();
    let digits: Vec<i64> = text.bytes().map(|c| (c - b'0') as i64).collect();
    let mut d = digits.clone();
    for _ in 0..100 {
        d = fft(&d);
    }
    println!("{}", digits_str(&d));

    let offset: usize = text[..7].parse().unwrap();
    let total = digits.len() * 10000;
    assert!(offset >= total / 2, "offset not in second half");
    let mut tail: Vec<i64> = (offset..total).map(|i| digits[i % digits.len()]).collect();
    for _ in 0..100 {
        let mut s = 0;
        for i in (0..tail.len()).rev() {
            s = (s + tail[i]) % 10;
            tail[i] = s;
        }
    }
    println!("{}", digits_str(&tail));
}
