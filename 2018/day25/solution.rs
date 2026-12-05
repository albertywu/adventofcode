// Union-find over points with Manhattan distance <= 3; answer is the number of components. Part 2: free star.
fn find(parent: &mut Vec<usize>, mut a: usize) -> usize {
    while parent[a] != a {
        parent[a] = parent[parent[a]];
        a = parent[a];
    }
    a
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let pts: Vec<Vec<i32>> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().split(',').map(|x| x.parse().unwrap()).collect())
        .collect();
    let mut parent: Vec<usize> = (0..pts.len()).collect();
    for i in 0..pts.len() {
        for j in 0..i {
            let d: i32 = (0..4).map(|k| (pts[i][k] - pts[j][k]).abs()).sum();
            if d <= 3 {
                let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                parent[a] = b;
            }
        }
    }
    let n = (0..pts.len()).filter(|&i| find(&mut parent, i) == i).count();
    println!("{}", n);
    println!("*");
}
