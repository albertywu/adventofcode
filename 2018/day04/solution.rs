// Sort records, build per-guard minute histograms of sleep, then pick by total sleep (1) and by peak minute (2).
use std::collections::HashMap;
use std::env;
use std::fs;

fn best(hist: &HashMap<u32, [u32; 60]>, score: impl Fn(&[u32; 60]) -> u32) -> u32 {
    let (g, h) = hist.iter().max_by_key(|(_, h)| score(h)).unwrap();
    let mut bm = 0;
    for m in 0..60 {
        if h[m] > h[bm] {
            bm = m;
        }
    }
    g * bm as u32
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
    lines.sort();
    let mut hist: HashMap<u32, [u32; 60]> = HashMap::new();
    let (mut guard, mut start) = (0u32, 0usize);
    for l in lines {
        let minute: usize = l[15..17].parse().unwrap();
        if let Some(rest) = l.split('#').nth(1) {
            guard = rest.split_whitespace().next().unwrap().parse().unwrap();
            hist.entry(guard).or_insert([0; 60]);
        } else if l.contains("falls") {
            start = minute;
        } else {
            let h = hist.get_mut(&guard).unwrap();
            for m in start..minute {
                h[m] += 1;
            }
        }
    }
    println!("{}", best(&hist, |h| h.iter().sum()));
    println!("{}", best(&hist, |h| *h.iter().max().unwrap()));
}
