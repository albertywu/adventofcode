// Brute-force MD5(door id + counter) for hashes with five leading zeros (hex); own MD5 implementation.
use std::env;
use std::fs;

// MD5 for messages shorter than 56 bytes (single block); K table is precomputed once by the caller.
fn md5_k() -> [u32; 64] {
    let mut k = [0u32; 64];
    for i in 0..64 {
        k[i] = ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32;
    }
    k
}

fn md5(msg: &[u8], k: &[u32; 64]) -> [u8; 16] {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14,
        20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6,
        10, 15, 21,
    ];
    let mut block = [0u8; 64];
    block[..msg.len()].copy_from_slice(msg);
    block[msg.len()] = 0x80;
    block[56..].copy_from_slice(&((msg.len() as u64) * 8).to_le_bytes());
    let mut m = [0u32; 16];
    for i in 0..16 {
        m[i] = u32::from_le_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
    }
    let (a0, b0, c0, d0) = (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
    for i in 0..64 {
        let (f, g) = match i / 16 {
            0 => ((b & c) | (!b & d), i),
            1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
            2 => (b ^ c ^ d, (3 * i + 5) % 16),
            _ => (c ^ (b | !d), (7 * i) % 16),
        };
        let f2 = f.wrapping_add(a).wrapping_add(k[i]).wrapping_add(m[g]);
        a = d;
        d = c;
        c = b;
        b = b.wrapping_add(f2.rotate_left(S[i]));
    }
    let mut out = [0u8; 16];
    for (i, v) in [a0.wrapping_add(a), b0.wrapping_add(b), c0.wrapping_add(c), d0.wrapping_add(d)].iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let id = fs::read_to_string(path).unwrap().trim().to_string();
    let k = md5_k();
    let hex = b"0123456789abcdef";
    let mut p1 = String::new();
    let mut p2 = [b'_'; 8];
    let mut found = 0;
    let mut i: u64 = 0;
    while found < 8 {
        let h = md5(format!("{}{}", id, i).as_bytes(), &k);
        i += 1;
        if h[0] != 0 || h[1] != 0 || h[2] >> 4 != 0 {
            continue;
        }
        let sixth = h[2] & 15;
        if p1.len() < 8 {
            p1.push(hex[sixth as usize] as char);
        }
        let pos = sixth as usize;
        if pos < 8 && p2[pos] == b'_' {
            p2[pos] = hex[(h[3] >> 4) as usize];
            found += 1;
        }
    }
    println!("{}", p1);
    println!("{}", String::from_utf8(p2.to_vec()).unwrap());
}
