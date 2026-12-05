// Cookies: enumerate every split of 100 teaspoons across the ingredients; part 2 requires exactly 500 calories.
fn rec(ings: &Vec<[i64; 5]>, i: usize, left: i64, tot: [i64; 5], best: &mut (i64, i64)) {
    if i == ings.len() - 1 {
        let mut t = tot;
        for k in 0..5 {
            t[k] += left * ings[i][k];
        }
        let score: i64 = t[..4].iter().map(|&v| v.max(0)).product();
        best.0 = best.0.max(score);
        if t[4] == 500 {
            best.1 = best.1.max(score);
        }
        return;
    }
    for a in 0..=left {
        let mut t = tot;
        for k in 0..5 {
            t[k] += a * ings[i][k];
        }
        rec(ings, i + 1, left - a, t, best);
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut ings: Vec<[i64; 5]> = vec![];
    for line in text.lines() {
        // "Name: capacity 3, durability 0, flavor 0, texture -3, calories 2"
        let nums: Vec<i64> = line
            .split(|c: char| c == ' ' || c == ',')
            .filter_map(|w| w.parse().ok())
            .collect();
        if nums.len() >= 5 {
            ings.push([nums[0], nums[1], nums[2], nums[3], nums[4]]);
        }
    }
    let mut best = (0, 0);
    rec(&ings, 0, 100, [0; 5], &mut best);
    println!("{}", best.0);
    println!("{}", best.1);
}
