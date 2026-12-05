// Simulate the fight (target selection by power/initiative, attacks by initiative).
// Part 2: scan boosts upward (outcome is non-monotonic); stalemates count as losses.
#[derive(Clone)]
struct Group {
    side: usize,
    n: i64,
    hp: i64,
    dmg: i64,
    ini: i64,
    weak: Vec<String>,
    imm: Vec<String>,
    typ: String,
}

fn damage(a: &Group, d: &Group) -> i64 {
    if d.imm.contains(&a.typ) {
        return 0;
    }
    let p = a.n * a.dmg;
    if d.weak.contains(&a.typ) { p * 2 } else { p }
}

fn parse_group(line: &str, side: usize) -> Group {
    let toks: Vec<&str> = line.split_whitespace().collect();
    let l = toks.len();
    let mut weak = vec![];
    let mut imm = vec![];
    if let (Some(s), Some(e)) = (line.find('('), line.find(')')) {
        for part in line[s + 1..e].split("; ") {
            if let Some(r) = part.strip_prefix("weak to ") {
                weak = r.split(", ").map(String::from).collect();
            } else if let Some(r) = part.strip_prefix("immune to ") {
                imm = r.split(", ").map(String::from).collect();
            }
        }
    }
    Group {
        side,
        n: toks[0].parse().unwrap(),
        hp: toks[4].parse().unwrap(),
        dmg: toks[l - 6].parse().unwrap(),
        typ: toks[l - 5].to_string(),
        ini: toks[l - 1].parse().unwrap(),
        weak,
        imm,
    }
}

fn fight(groups: &[Group], boost: i64) -> (i32, i64) {
    let mut gs: Vec<Group> = groups.to_vec();
    for g in gs.iter_mut() {
        if g.side == 0 {
            g.dmg += boost;
        }
    }
    loop {
        gs.retain(|g| g.n > 0);
        if gs.iter().all(|g| g.side == gs[0].side) {
            break;
        }
        let mut order: Vec<usize> = (0..gs.len()).collect();
        order.sort_by_key(|&i| (-(gs[i].n * gs[i].dmg), -gs[i].ini));
        let mut taken = vec![false; gs.len()];
        let mut target: Vec<Option<usize>> = vec![None; gs.len()];
        for &a in &order {
            let mut best: Option<((i64, i64, i64), usize)> = None;
            for d in 0..gs.len() {
                if gs[d].side == gs[a].side || taken[d] {
                    continue;
                }
                let dm = damage(&gs[a], &gs[d]);
                if dm == 0 {
                    continue;
                }
                let key = (dm, gs[d].n * gs[d].dmg, gs[d].ini);
                if best.map_or(true, |(k, _)| key > k) {
                    best = Some((key, d));
                }
            }
            if let Some((_, d)) = best {
                taken[d] = true;
                target[a] = Some(d);
            }
        }
        let mut att: Vec<usize> = (0..gs.len()).collect();
        att.sort_by_key(|&i| -gs[i].ini);
        let mut killed = 0;
        for a in att {
            if gs[a].n <= 0 {
                continue;
            }
            if let Some(d) = target[a] {
                let k = (damage(&gs[a], &gs[d]) / gs[d].hp).min(gs[d].n);
                gs[d].n -= k;
                killed += k;
            }
        }
        if killed == 0 {
            return (-1, 0);
        }
    }
    (gs[0].side as i32, gs.iter().map(|g| g.n).sum())
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut groups = vec![];
    let mut side = 0;
    for line in text.lines().map(|l| l.trim()) {
        if line.starts_with("Immune") {
            side = 0;
        } else if line.starts_with("Infection") {
            side = 1;
        } else if !line.is_empty() {
            groups.push(parse_group(line, side));
        }
    }
    println!("{}", fight(&groups, 0).1);
    let mut boost = 1;
    loop {
        let (w, u) = fight(&groups, boost);
        if w == 0 {
            println!("{}", u);
            break;
        }
        boost += 1;
    }
}
