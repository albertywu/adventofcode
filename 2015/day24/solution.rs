// Smallest group size first, minimise product among sum-matching combos, requiring the rest to split into the other groups.
use std::fs;

fn can_split(items: &[i64], groups: i64, target: i64) -> bool {
    if groups == 1 {
        return true;
    }
    fn rec(items: &[i64], used: &mut Vec<bool>, i: usize, s: i64, groups: i64, target: i64) -> bool {
        if s == target {
            let rest: Vec<i64> = items.iter().enumerate().filter(|(j, _)| !used[*j]).map(|(_, &x)| x).collect();
            return can_split(&rest, groups - 1, target);
        }
        if s > target || i == items.len() {
            return false;
        }
        used[i] = true;
        let ok = rec(items, used, i + 1, s + items[i], groups, target);
        used[i] = false;
        ok || rec(items, used, i + 1, s, groups, target)
    }
    rec(items, &mut vec![false; items.len()], 0, 0, groups, target)
}

struct Search<'a> {
    w: &'a [i64],
    groups: i64,
    target: i64,
    pick: Vec<bool>,
    best: Option<u64>,
}

impl<'a> Search<'a> {
    fn rec(&mut self, i: usize, left: usize, sum: i64, qe: u64) {
        if sum > self.target {
            return;
        }
        if left == 0 {
            if sum != self.target || self.best.map_or(false, |b| qe >= b) {
                return;
            }
            let rest: Vec<i64> = self.w.iter().enumerate().filter(|(j, _)| !self.pick[*j]).map(|(_, &x)| x).collect();
            if can_split(&rest, self.groups - 1, self.target) {
                self.best = Some(qe);
            }
            return;
        }
        if self.w.len() - i < left {
            return;
        }
        self.pick[i] = true;
        self.rec(i + 1, left - 1, sum + self.w[i], qe * self.w[i] as u64);
        self.pick[i] = false;
        self.rec(i + 1, left, sum, qe);
    }
}

fn solve(w: &[i64], groups: i64) -> u64 {
    let target = w.iter().sum::<i64>() / groups;
    for k in 1..=w.len() {
        let mut s = Search { w, groups, target, pick: vec![false; w.len()], best: None };
        s.rec(0, k, 0, 1);
        if let Some(b) = s.best {
            return b;
        }
    }
    0
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let w: Vec<i64> = fs::read_to_string(path).unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
    println!("{}", solve(&w, 3));
    println!("{}", solve(&w, 4));
}
