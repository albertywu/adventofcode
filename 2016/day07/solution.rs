// Split each address into supernet/hypernet parts; TLS = ABBA outside only, SSL = ABA outside with matching BAB inside.
use std::collections::HashSet;
use std::env;
use std::fs;

fn abba(s: &[u8]) -> bool {
    s.windows(4).any(|w| w[0] == w[3] && w[1] == w[2] && w[0] != w[1])
}

fn abas(s: &[u8]) -> Vec<[u8; 3]> {
    s.windows(3).filter(|w| w[0] == w[2] && w[0] != w[1]).map(|w| [w[0], w[1], w[2]]).collect()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for l in data.split_whitespace() {
        let parts: Vec<&[u8]> = l.split(|c| c == '[' || c == ']').map(|s| s.as_bytes()).collect();
        let out: Vec<&[u8]> = parts.iter().step_by(2).cloned().collect();
        let hyp: Vec<&[u8]> = parts.iter().skip(1).step_by(2).cloned().collect();
        if out.iter().any(|s| abba(s)) && !hyp.iter().any(|s| abba(s)) {
            p1 += 1;
        }
        let hs: HashSet<[u8; 3]> = hyp.iter().flat_map(|h| abas(h)).collect();
        if out.iter().flat_map(|o| abas(o)).any(|a| hs.contains(&[a[1], a[0], a[1]])) {
            p2 += 1;
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
