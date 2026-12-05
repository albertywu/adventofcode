// BFS over (room, path) states; doors open per MD5(passcode+path). Part 1 = first path to the vault,
// part 2 = length of the longest path that reaches it (paths stop at the vault).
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

fn main() {
    let file = std::env::args().nth(1).unwrap_or("input.txt".into());
    let pw = std::fs::read_to_string(file).unwrap().trim().to_string();
    let k = md5_k();
    let dirs: [(char, i32, i32); 4] = [('U', 0, -1), ('D', 0, 1), ('L', -1, 0), ('R', 1, 0)];
    let mut shortest: Option<String> = None;
    let mut longest = 0;
    let mut level: Vec<(i32, i32, String)> = vec![(0, 0, String::new())];
    while !level.is_empty() {
        let mut next = Vec::new();
        for (x, y, path) in level {
            if x == 3 && y == 3 {
                if shortest.is_none() {
                    shortest = Some(path.clone());
                }
                longest = path.len();
                continue;
            }
            let h = hex_bytes(&md5(format!("{}{}", pw, path).as_bytes(), &k));
            for (i, &(d, dx, dy)) in dirs.iter().enumerate() {
                let (nx, ny) = (x + dx, y + dy);
                if b"bcdef".contains(&h[i]) && (0..4).contains(&nx) && (0..4).contains(&ny) {
                    next.push((nx, ny, format!("{}{}", path, d)));
                }
            }
        }
        level = next;
    }
    println!("{}", shortest.unwrap());
    println!("{}", longest);
}
