// Recursive-descent parse of the BITS bitstream; returns (version sum, value, next position) per packet.
fn num(bits: &[u8], from: usize, to: usize) -> u64 {
    bits[from..to].iter().fold(0, |a, &b| a * 2 + b as u64)
}

fn parse(bits: &[u8], mut pos: usize) -> (u64, u64, usize) {
    let mut version = num(bits, pos, pos + 3);
    let type_id = num(bits, pos + 3, pos + 6);
    pos += 6;
    if type_id == 4 {
        let mut value = 0;
        loop {
            let last = bits[pos] == 0;
            value = value * 16 + num(bits, pos + 1, pos + 5);
            pos += 5;
            if last {
                break;
            }
        }
        return (version, value, pos);
    }
    let mut vals = Vec::new();
    if bits[pos] == 0 {
        let end = pos + 16 + num(bits, pos + 1, pos + 16) as usize;
        pos += 16;
        while pos < end {
            let (v, val, p) = parse(bits, pos);
            version += v;
            vals.push(val);
            pos = p;
        }
    } else {
        let count = num(bits, pos + 1, pos + 12);
        pos += 12;
        for _ in 0..count {
            let (v, val, p) = parse(bits, pos);
            version += v;
            vals.push(val);
            pos = p;
        }
    }
    let value = match type_id {
        0 => vals.iter().sum(),
        1 => vals.iter().product(),
        2 => *vals.iter().min().unwrap(),
        3 => *vals.iter().max().unwrap(),
        5 => (vals[0] > vals[1]) as u64,
        6 => (vals[0] < vals[1]) as u64,
        _ => (vals[0] == vals[1]) as u64,
    };
    (version, value, pos)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let mut bits = Vec::new();
    for c in data.trim().chars() {
        let v = c.to_digit(16).unwrap();
        for i in (0..4).rev() {
            bits.push(((v >> i) & 1) as u8);
        }
    }
    let (version_sum, value, _) = parse(&bits, 0);
    println!("{}", version_sum);
    println!("{}", value);
}
