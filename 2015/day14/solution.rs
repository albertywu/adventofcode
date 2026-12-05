// Reindeer race: closed-form distance for part 1; part 2 simulates second by second awarding leaders a point.
const T: i64 = 2503;

fn dist(d: &[i64; 3], t: i64) -> i64 {
    let (speed, fly, rest) = (d[0], d[1], d[2]);
    let full = t / (fly + rest);
    let rem = t % (fly + rest);
    speed * (full * fly + rem.min(fly))
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut deer: Vec<[i64; 3]> = vec![];
    for line in text.lines() {
        let nums: Vec<i64> = line.split_whitespace().filter_map(|w| w.parse().ok()).collect();
        if nums.len() >= 3 {
            deer.push([nums[0], nums[1], nums[2]]);
        }
    }
    println!("{}", deer.iter().map(|d| dist(d, T)).max().unwrap());
    let mut pts = vec![0; deer.len()];
    for t in 1..=T {
        let ds: Vec<i64> = deer.iter().map(|d| dist(d, t)).collect();
        let lead = *ds.iter().max().unwrap();
        for (i, &x) in ds.iter().enumerate() {
            if x == lead {
                pts[i] += 1;
            }
        }
    }
    println!("{}", pts.iter().max().unwrap());
}
