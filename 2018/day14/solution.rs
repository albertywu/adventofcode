// Simulate the two elves on a digit scoreboard (Vec<u8>).
// Part 1: ten scores after N recipes; part 2: index where the digits of N first appear.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let s = fs::read_to_string(path).unwrap();
    let s = s.trim();
    let n: usize = s.parse().unwrap();
    let target: Vec<u8> = s.bytes().map(|b| b - b'0').collect();
    let tl = target.len();
    let mut board: Vec<u8> = vec![3, 7];
    let (mut a, mut b) = (0usize, 1usize);
    let mut p1 = String::new();
    let mut p2: Option<usize> = None;
    while p2.is_none() {
        let t = board[a] + board[b];
        if t >= 10 {
            board.push(1);
            if p2.is_none() && board.len() >= tl && board[board.len() - tl..] == target[..] {
                p2 = Some(board.len() - tl);
            }
        }
        board.push(t % 10);
        if p2.is_none() && board.len() >= tl && board[board.len() - tl..] == target[..] {
            p2 = Some(board.len() - tl);
        }
        a = (a + 1 + board[a] as usize) % board.len();
        b = (b + 1 + board[b] as usize) % board.len();
        if p1.is_empty() && board.len() >= n + 10 {
            p1 = board[n..n + 10].iter().map(|d| (b'0' + d) as char).collect();
        }
    }
    println!("{}", p1);
    println!("{}", p2.unwrap());
}
