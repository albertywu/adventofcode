// Keep the plant pattern as (offset, trimmed string); once the pattern stops changing shape it just drifts, so extrapolate.
use std::collections::HashSet;
use std::env;
use std::fs;

fn trim(off: i64, s: &str) -> (i64, String) {
    let t = s.trim_start_matches('.');
    (off + (s.len() - t.len()) as i64, t.trim_end_matches('.').to_string())
}

fn total(off: i64, s: &str) -> i64 {
    s.bytes().enumerate().filter(|(_, c)| *c == b'#').map(|(i, _)| off + i as i64).sum()
}

fn after(init: &str, rules: &HashSet<String>, gens: i64) -> i64 {
    let (mut off, mut s) = trim(0, init);
    for g in 0..gens {
        let p = format!("....{}....", s);
        let new: String = (0..p.len() - 4).map(|i| if rules.contains(&p[i..i + 5]) { '#' } else { '.' }).collect();
        let (noff, ns) = trim(off - 2, &new);
        if ns == s {
            // same shape: it only slides by (noff - off) each generation
            let n = ns.bytes().filter(|&c| c == b'#').count() as i64;
            return total(noff, &ns) + n * (noff - off) * (gens - g - 1);
        }
        off = noff;
        s = ns;
    }
    total(off, &s)
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let init = lines[0].split(": ").nth(1).unwrap().trim().to_string();
    let rules: HashSet<String> = lines[2..]
        .iter()
        .map(|l| l.trim())
        .filter(|l| l.len() >= 5 && l.ends_with('#'))
        .map(|l| l[..5].to_string())
        .collect();
    println!("{}", after(&init, &rules, 20));
    println!("{}", after(&init, &rules, 50_000_000_000));
}
