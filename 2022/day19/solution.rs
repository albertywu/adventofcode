// Day 19: DFS over "which robot to build next" (skipping idle minutes), capping robot counts at the max useful
// per resource and pruning with an optimistic geode bound.
use std::fs;

fn cdiv(a: i32, b: i32) -> i32 {
    if a <= 0 {
        0
    } else {
        (a + b - 1) / b
    }
}

struct Bp {
    ore_o: i32,
    clay_o: i32,
    obs_o: i32,
    obs_c: i32,
    geo_o: i32,
    geo_b: i32,
    max_ore: i32,
}

#[derive(Clone, Copy)]
struct St {
    t: i32,
    res: [i32; 3],
    rob: [i32; 3],
    geodes: i32,
}

fn dfs(b: &Bp, s: St, best: &mut i32) {
    let St { t, res: [ore, clay, obs], rob: [r_ore, r_clay, r_obs], geodes } = s;
    if geodes > *best {
        *best = geodes;
    }
    if geodes + t * (t - 1) / 2 <= *best {
        return;
    }
    if r_obs > 0 {
        let w = cdiv(b.geo_o - ore, r_ore).max(cdiv(b.geo_b - obs, r_obs)) + 1;
        if w < t {
            let n = St { t: t - w, res: [ore + r_ore * w - b.geo_o, clay + r_clay * w, obs + r_obs * w - b.geo_b], rob: s.rob, geodes: geodes + t - w };
            dfs(b, n, best);
        }
    }
    if r_clay > 0 && r_obs < b.obs_c {
        let w = cdiv(b.obs_o - ore, r_ore).max(cdiv(b.obs_c - clay, r_clay)) + 1;
        if w < t - 1 {
            let n = St { t: t - w, res: [ore + r_ore * w - b.obs_o, clay + r_clay * w - b.obs_c, obs + r_obs * w], rob: [r_ore, r_clay, r_obs + 1], geodes };
            dfs(b, n, best);
        }
    }
    if r_clay < b.obs_c {
        let w = cdiv(b.clay_o - ore, r_ore) + 1;
        if w < t - 2 {
            let n = St { t: t - w, res: [ore + r_ore * w - b.clay_o, clay + r_clay * w, obs + r_obs * w], rob: [r_ore, r_clay + 1, r_obs], geodes };
            dfs(b, n, best);
        }
    }
    if r_ore < b.max_ore {
        let w = cdiv(b.ore_o - ore, r_ore) + 1;
        if w < t - 1 {
            let n = St { t: t - w, res: [ore + r_ore * w - b.ore_o, clay + r_clay * w, obs + r_obs * w], rob: [r_ore + 1, r_clay, r_obs], geodes };
            dfs(b, n, best);
        }
    }
}

fn solve(v: &[i32], minutes: i32) -> i32 {
    let b = Bp { ore_o: v[1], clay_o: v[2], obs_o: v[3], obs_c: v[4], geo_o: v[5], geo_b: v[6], max_ore: v[1].max(v[2]).max(v[3]).max(v[5]) };
    let mut best = 0;
    dfs(&b, St { t: minutes, res: [0; 3], rob: [1, 0, 0], geodes: 0 }, &mut best);
    best
}

fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(p).unwrap();
    let bps: Vec<Vec<i32>> = text
        .split("Blueprint")
        .skip(1)
        .map(|c| c.split(|ch: char| !ch.is_ascii_digit()).filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect())
        .collect();
    println!("{}", bps.iter().map(|bp| bp[0] * solve(bp, 24)).sum::<i32>());
    println!("{}", bps.iter().take(3).map(|bp| solve(bp, 32)).product::<i32>());
}
