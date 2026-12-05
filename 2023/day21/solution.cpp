// Day 21: BFS distances on the infinitely tiled map. Part 2: reachable count is quadratic in k for steps = r + k*size, so fit through k=0,1,2.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> grid;
    string line;
    while (getline(in, line)) if (!line.empty()) grid.push_back(line);
    int n = grid.size();
    pair<int, int> start;
    for (int r = 0; r < n; r++)
        for (int c = 0; c < n; c++) if (grid[r][c] == 'S') start = {r, c};
    const ll STEPS = 26501365;
    int rem = STEPS % n;
    ll k = STEPS / n;
    int limit = rem + 2 * n;
    map<pair<int, int>, int> dist;
    dist[start] = 0;
    vector<pair<int, int>> frontier = {start};
    auto md = [&](int a) { return ((a % n) + n) % n; };
    for (int d = 1; d <= limit; d++) {
        vector<pair<int, int>> next;
        for (auto [r, c] : frontier) {
            pair<int, int> qs[4] = {{r + 1, c}, {r - 1, c}, {r, c + 1}, {r, c - 1}};
            for (auto q : qs)
                if (!dist.count(q) && grid[md(q.first)][md(q.second)] != '#') { dist[q] = d; next.push_back(q); }
        }
        frontier = next;
    }
    auto reach = [&](int s) { ll cnt = 0; for (auto& [p, d] : dist) if (d <= s && d % 2 == s % 2) cnt++; return cnt; };
    printf("%lld\n", reach(64));
    ll a0 = reach(rem), a1 = reach(rem + n), a2 = reach(rem + 2 * n);
    printf("%lld\n", a0 + k * (a1 - a0) + k * (k - 1) / 2 * (a2 - 2 * a1 + a0));
}
