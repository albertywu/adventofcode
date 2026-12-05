// Lazily extend a list of (optionally stretched) MD5 hashes in parallel blocks; a key is an index whose first
// triple char appears five times in a row in one of the next 1000 hashes.
use std::thread;

// ---- MD5 (own implementation) ----
const MD5_S: [u32; 64] = [7,12,17,22,7,12,17,22,7,12,17,22,7,12,17,22,5,9,14,20,5,9,14,20,5,9,14,20,5,9,14,20,4,11,16,23,4,11,16,23,4,11,16,23,4,11,16,23,6,10,15,21,6,10,15,21,6,10,15,21,6,10,15,21];

fn md5_k() -> [u32; 64] {
    let mut k = [0u32; 64];
    for i in 0..64 {
        k[i] = (((i as f64 + 1.0).sin().abs()) * 4294967296.0) as u32;
    }
    k
}

fn md5_compress(st: &mut [u32; 4], chunk: &[u8], k: &[u32; 64]) {
    let mut m = [0u32; 16];
    for i in 0..16 {
        m[i] = u32::from_le_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
    }
    let (mut a, mut b, mut c, mut d) = (st[0], st[1], st[2], st[3]);
    for i in 0..64 {
        let (mut f, g);
        match i / 16 {
            0 => { f = (b & c) | (!b & d); g = i; }
            1 => { f = (d & b) | (!d & c); g = (5 * i + 1) % 16; }
            2 => { f = b ^ c ^ d; g = (3 * i + 5) % 16; }
            _ => { f = c ^ (b | !d); g = (7 * i) % 16; }
        }
        f = f.wrapping_add(a).wrapping_add(k[i]).wrapping_add(m[g]);
        a = d; d = c; c = b;
        b = b.wrapping_add(f.rotate_left(MD5_S[i]));
    }
    st[0] = st[0].wrapping_add(a); st[1] = st[1].wrapping_add(b);
    st[2] = st[2].wrapping_add(c); st[3] = st[3].wrapping_add(d);
}

fn md5(msg: &[u8], k: &[u32; 64]) -> [u8; 16] {
    let mut st = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476];
    let full = msg.len() / 64 * 64;
    for c in msg[..full].chunks(64) {
        md5_compress(&mut st, c, k);
    }
    let rest = &msg[full..];
    let mut tail = [0u8; 128];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    let n = if rest.len() < 56 { 64 } else { 128 };
    tail[n - 8..n].copy_from_slice(&((msg.len() as u64) * 8).to_le_bytes());
    for c in tail[..n].chunks(64) {
        md5_compress(&mut st, c, k);
    }
    let mut out = [0u8; 16];
    for i in 0..4 {
        out[4 * i..4 * i + 4].copy_from_slice(&st[i].to_le_bytes());
    }
    out
}

// lowercase hex digits of a digest as ASCII bytes
fn hex_bytes(d: &[u8; 16]) -> [u8; 32] {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut o = [0u8; 32];
    for i in 0..16 {
        o[2 * i] = H[(d[i] >> 4) as usize];
        o[2 * i + 1] = H[(d[i] & 15) as usize];
    }
    o
}

fn hex(d: &[u8; 16]) -> String {
    String::from_utf8(hex_bytes(d).to_vec()).unwrap()
}
// ---- end MD5 ----

#[derive(Clone, Copy)]
struct Info {
    triple: i32, // first triple hex digit or -1
    quint: u32,  // bitmask of digits appearing 5 in a row
}

fn nibble(c: u8) -> u32 {
    if c <= b'9' { (c - b'0') as u32 } else { (c - b'a' + 10) as u32 }
}

fn analyse(s: &[u8; 32]) -> Info {
    let mut r = Info { triple: -1, quint: 0 };
    for i in 0..30 {
        if s[i] == s[i + 1] && s[i] == s[i + 2] {
            let v = nibble(s[i]);
            if r.triple < 0 {
                r.triple = v as i32;
            }
            if i + 4 < 32 && s[i] == s[i + 3] && s[i] == s[i + 4] {
                r.quint |= 1 << v;
            }
        }
    }
    r
}

fn hash_info(salt: &str, i: usize, stretch: usize, k: &[u32; 64]) -> Info {
    let mut buf = hex_bytes(&md5(format!("{}{}", salt, i).as_bytes(), k));
    for _ in 0..stretch {
        buf = hex_bytes(&md5(&buf, k));
    }
    analyse(&buf)
}

fn nth_key(salt: &str, stretch: usize, want: usize, k: &[u32; 64]) -> usize {
    let workers = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let block = 2048;
    let mut infos: Vec<Info> = Vec::new();
    let mut keys = 0;
    let mut i = 0;
    loop {
        while infos.len() < i + 1001 {
            let start = infos.len();
            let mut out = vec![Info { triple: -1, quint: 0 }; block];
            let per = (block + workers - 1) / workers;
            thread::scope(|s| {
                for (w, part) in out.chunks_mut(per).enumerate() {
                    s.spawn(move || {
                        for (j, slot) in part.iter_mut().enumerate() {
                            *slot = hash_info(salt, start + w * per + j, stretch, k);
                        }
                    });
                }
            });
            infos.extend(out);
        }
        let t = infos[i].triple;
        if t >= 0 && infos[i + 1..=i + 1000].iter().any(|x| x.quint >> t & 1 == 1) {
            keys += 1;
            if keys == want {
                return i;
            }
        }
        i += 1;
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let salt = std::fs::read_to_string(path).unwrap().trim().to_string();
    let k = md5_k();
    println!("{}", nth_key(&salt, 0, 64, &k));
    println!("{}", nth_key(&salt, 2016, 64, &k));
}
