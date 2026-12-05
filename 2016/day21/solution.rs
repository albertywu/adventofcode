// Apply the scramble ops directly; part 2 finds the unscrambled password by trying all permutations.
use std::env;
use std::fs;

fn rot_right(s: &mut Vec<u8>, k: i64) {
    let n = s.len() as i64;
    let k = (((k % n) + n) % n) as usize;
    s.rotate_right(k);
}

fn scramble(input: &[u8], ops: &[Vec<String>]) -> Vec<u8> {
    let mut s = input.to_vec();
    let pos = |s: &Vec<u8>, c: &str| s.iter().position(|&b| b == c.as_bytes()[0]).unwrap();
    for o in ops {
        let num = |i: usize| o[i].parse::<usize>().unwrap();
        match (o[0].as_str(), o[1].as_str()) {
            ("swap", "position") => s.swap(num(2), num(5)),
            ("swap", _) => {
                let (x, y) = (pos(&s, &o[2]), pos(&s, &o[5]));
                s.swap(x, y);
            }
            ("rotate", "left") => rot_right(&mut s, -(num(2) as i64)),
            ("rotate", "right") => rot_right(&mut s, num(2) as i64),
            ("rotate", _) => {
                let i = pos(&s, &o[6]);
                rot_right(&mut s, (1 + i + if i >= 4 { 1 } else { 0 }) as i64);
            }
            ("reverse", _) => s[num(2)..=num(4)].reverse(),
            _ => {
                let c = s.remove(num(2));
                s.insert(num(5), c);
            }
        }
    }
    s
}

fn find(target: &[u8], cur: &mut Vec<u8>, rest: &mut Vec<u8>, ops: &[Vec<String>]) -> Option<Vec<u8>> {
    if rest.is_empty() {
        return if scramble(cur, ops) == target { Some(cur.clone()) } else { None };
    }
    for i in 0..rest.len() {
        let c = rest.remove(i);
        cur.push(c);
        if let Some(r) = find(target, cur, rest, ops) {
            return Some(r);
        }
        cur.pop();
        rest.insert(i, c);
    }
    None
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let ops: Vec<Vec<String>> = data
        .trim()
        .lines()
        .map(|l| l.split_whitespace().map(String::from).collect())
        .collect();
    println!("{}", String::from_utf8(scramble(b"abcdefgh", &ops)).unwrap());
    let r = find(b"fbgdceah", &mut vec![], &mut b"abcdefgh".to_vec(), &ops).unwrap();
    println!("{}", String::from_utf8(r).unwrap());
}
