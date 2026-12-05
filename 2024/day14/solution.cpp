// Part 1: advance 100 s with modular wrap and multiply quadrant counts.
// Part 2: the tree appears at the first second when every robot stands on its own tile.
#include <bits/stdc++.h>
using namespace std;

static int md(int a, int m) { return ((a % m) + m) % m; }

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<array<int, 4>> robots;
    string line;
    while (getline(f, line)) {
        vector<int> v;
        for (size_t i = 0; i < line.size();) {
            if (isdigit(line[i]) || line[i] == '-') {
                size_t j = i + 1;
                while (j < line.size() && isdigit(line[j])) j++;
                v.push_back(stoi(line.substr(i, j - i)));
                i = j;
            } else i++;
        }
        if (v.size() == 4) robots.push_back({v[0], v[1], v[2], v[3]});
    }
    int W = 101, H = 103;
    if (robots.size() == 12) W = 11, H = 7;
    long long q[4] = {0, 0, 0, 0};
    for (auto& r : robots) {
        int px = md(r[0] + r[2] * 100, W), py = md(r[1] + r[3] * 100, H);
        if (px != W / 2 && py != H / 2) q[(px > W / 2) * 2 + (py > H / 2)]++;
    }
    printf("%lld\n", q[0] * q[1] * q[2] * q[3]);
    int ans = -1;
    for (int t = 1; t <= W * H && ans < 0; t++) {
        set<int> seen;
        for (auto& r : robots) seen.insert(md(r[0] + r[2] * t, W) * H + md(r[1] + r[3] * t, H));
        if (seen.size() == robots.size()) ans = t;
    }
    printf("%d\n", ans);
}
