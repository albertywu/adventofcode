// Day 13: parse packets into a tree, compare recursively; part 2 counts packets below each divider.
use std::cmp::Ordering;
use std::fs;

enum V {
    N(i64),
    L(Vec<V>),
}

fn parse(s: &[u8], i: &mut usize) -> V {
    if s[*i] == b'[' {
        *i += 1;
        let mut v = Vec::new();
        while s[*i] != b']' {
            if s[*i] == b',' {
                *i += 1;
            }
            v.push(parse(s, i));
        }
        *i += 1;
        V::L(v)
    } else {
        let mut n = 0;
        while s[*i].is_ascii_digit() {
            n = n * 10 + (s[*i] - b'0') as i64;
            *i += 1;
        }
        V::N(n)
    }
}

fn cmp(a: &V, b: &V) -> Ordering {
    match (a, b) {
        (V::N(x), V::N(y)) => x.cmp(y),
        (V::L(x), V::L(y)) => {
            for (p, q) in x.iter().zip(y.iter()) {
                let c = cmp(p, q);
                if c != Ordering::Equal {
                    return c;
                }
            }
            x.len().cmp(&y.len())
        }
        (V::N(x), V::L(_)) => cmp(&V::L(vec![V::N(*x)]), b),
        (V::L(_), V::N(y)) => cmp(a, &V::L(vec![V::N(*y)])),
    }
}

fn divider(n: i64) -> V {
    V::L(vec![V::L(vec![V::N(n)])])
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(path).unwrap();
    let pk: Vec<V> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| parse(l.as_bytes(), &mut 0))
        .collect();
    let mut p1 = 0;
    for i in 0..pk.len() / 2 {
        if cmp(&pk[2 * i], &pk[2 * i + 1]) == Ordering::Less {
            p1 += i + 1;
        }
    }
    let (d2, d6) = (divider(2), divider(6));
    let mut i2 = 1;
    let mut i6 = 2;
    for p in &pk {
        if cmp(p, &d2) == Ordering::Less {
            i2 += 1;
            i6 += 1;
        } else if cmp(p, &d6) == Ordering::Less {
            i6 += 1;
        }
    }
    println!("{}", p1);
    println!("{}", i2 * i6);
}
