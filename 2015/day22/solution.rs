// Depth-first search over spell choices with pruning by best mana spent so far; part 2 loses 1 hp per player turn.
use std::env;
use std::fs;

const COST: [i32; 5] = [53, 73, 113, 173, 229];

#[derive(Clone, Copy)]
struct State {
    hp: i32,
    mana: i32,
    bh: i32,
    sh: i32,
    po: i32,
    rc: i32,
    armor: i32,
}

fn effects(s: &mut State) {
    s.armor = 0;
    if s.sh > 0 {
        s.armor = 7;
        s.sh -= 1;
    }
    if s.po > 0 {
        s.bh -= 3;
        s.po -= 1;
    }
    if s.rc > 0 {
        s.mana += 101;
        s.rc -= 1;
    }
}

fn dfs(mut s: State, spent: i32, hard: bool, bdmg: i32, best: &mut i32) {
    if spent >= *best {
        return;
    }
    if hard {
        s.hp -= 1;
        if s.hp <= 0 {
            return;
        }
    }
    effects(&mut s);
    if s.bh <= 0 {
        *best = spent;
        return;
    }
    for i in 0..5 {
        if COST[i] > s.mana || (i == 2 && s.sh > 0) || (i == 3 && s.po > 0) || (i == 4 && s.rc > 0) {
            continue;
        }
        let mut t = s;
        t.mana -= COST[i];
        match i {
            0 => t.bh -= 4,
            1 => {
                t.bh -= 2;
                t.hp += 2;
            }
            2 => t.sh = 6,
            3 => t.po = 6,
            _ => t.rc = 5,
        }
        let sp = spent + COST[i];
        if t.bh > 0 {
            effects(&mut t);
            if t.bh > 0 {
                t.hp -= 1.max(bdmg - t.armor);
                if t.hp <= 0 {
                    continue;
                }
            }
        }
        if t.bh <= 0 {
            if sp < *best {
                *best = sp;
            }
            continue;
        }
        dfs(t, sp, hard, bdmg, best);
    }
}

fn solve(bhp: i32, bdmg: i32, hard: bool) -> i32 {
    let mut best = i32::MAX;
    let s = State { hp: 50, mana: 500, bh: bhp, sh: 0, po: 0, rc: 0, armor: 0 };
    dfs(s, 0, hard, bdmg, &mut best);
    best
}

fn main() {
    let p = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(p).unwrap();
    let v: Vec<i32> = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    println!("{}", solve(v[0], v[1], false));
    println!("{}", solve(v[0], v[1], true));
}
