// Hex grid with axial coords; distance = (|q|+|r|+|q+r|)/2. p1 = final distance, p2 = max distance along the path.
fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let (mut q, mut r, mut best) = (0i32, 0i32, 0i32);
    let dist = |q: i32, r: i32| (q.abs() + r.abs() + (q + r).abs()) / 2;
    for step in data.trim().split(',') {
        let (dq, dr) = match step.trim() {
            "n" => (0, -1),
            "s" => (0, 1),
            "ne" => (1, -1),
            "sw" => (-1, 1),
            "nw" => (-1, 0),
            "se" => (1, 0),
            _ => panic!("bad step"),
        };
        q += dq;
        r += dr;
        best = best.max(dist(q, r));
    }
    println!("{}", dist(q, r));
    println!("{}", best);
}
