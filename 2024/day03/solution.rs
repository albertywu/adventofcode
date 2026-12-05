// Day 3: hand-written scan for mul(a,b)/do()/don't() (no regex crate); part 2 honours the enable flag.
fn num(b: &[u8], i: &mut usize) -> Option<i64> {
    let st = *i;
    while *i < b.len() && b[*i].is_ascii_digit() && *i - st < 3 { *i += 1; }
    if *i == st { return None; }
    Some(std::str::from_utf8(&b[st..*i]).unwrap().parse().unwrap())
}
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read(p).unwrap();
    let (mut p1, mut p2, mut on) = (0i64, 0i64, true);
    let mut i = 0;
    while i < s.len() {
        let r = &s[i..];
        if r.starts_with(b"do()") { on = true; i += 4; }
        else if r.starts_with(b"don't()") { on = false; i += 7; }
        else if r.starts_with(b"mul(") {
            let mut j = i + 4;
            if let Some(a) = num(&s, &mut j) {
                if j < s.len() && s[j] == b',' {
                    j += 1;
                    if let Some(b) = num(&s, &mut j) {
                        if j < s.len() && s[j] == b')' {
                            p1 += a * b;
                            if on { p2 += a * b; }
                        }
                    }
                }
            }
            i += 1;
        } else { i += 1; }
    }
    println!("{}\n{}", p1, p2);
}
