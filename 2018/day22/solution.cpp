// Erosion levels computed on a dense grid. Part 1: sum of region types in the target rectangle.
// Part 2: A* over (x, y, tool); tool t is allowed in a region of type k iff t != k
// (0 = neither, 1 = torch, 2 = climbing gear; types 0 rocky, 1 wet, 2 narrow).
// The grid is capped at `cap`; any state outside costs >= cap to reach, so if the answer is
// <= cap the cap cannot have mattered, otherwise the cap is doubled and the search repeated.
#include <algorithm>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <queue>
#include <sstream>
#include <string>
#include <tuple>
#include <vector>
using namespace std;

using Grid = vector<vector<int>>;

Grid build(long depth, int n, int tx, int ty) {
    vector<vector<long>> ero(n, vector<long>(n));
    Grid typ(n, vector<int>(n));
    for (int y = 0; y < n; y++)
        for (int x = 0; x < n; x++) {
            long gi;
            if ((x == 0 && y == 0) || (x == tx && y == ty)) gi = 0;
            else if (y == 0) gi = x * 16807L;
            else if (x == 0) gi = y * 48271L;
            else gi = ero[y][x - 1] * ero[y - 1][x];
            ero[y][x] = (gi + depth) % 20183;
            typ[y][x] = ero[y][x] % 3;
        }
    return typ;
}

using State = tuple<int, int, int, int, int>;  // f, g, x, y, tool

int search(const Grid& typ, int n, int tx, int ty) {
    auto h = [&](int x, int y, int t) { return abs(x - tx) + abs(y - ty) + (t != 1 ? 7 : 0); };
    auto idx = [&](int x, int y, int t) { return (y * n + x) * 3 + t; };
    vector<int> best(n * n * 3, 1 << 30);
    best[idx(0, 0, 1)] = 0;
    priority_queue<State, vector<State>, greater<State>> pq;
    pq.push({h(0, 0, 1), 0, 0, 0, 1});
    const int dx[4] = {1, -1, 0, 0}, dy[4] = {0, 0, 1, -1};
    while (!pq.empty()) {
        auto [f, g, x, y, t] = pq.top();
        pq.pop();
        if (x == tx && y == ty && t == 1) return g;
        if (best[idx(x, y, t)] < g) continue;
        vector<tuple<int, int, int, int>> nxt = {{x, y, 3 - t - typ[y][x], g + 7}};
        for (int d = 0; d < 4; d++) {
            int nx = x + dx[d], ny = y + dy[d];
            if (nx >= 0 && nx < n && ny >= 0 && ny < n && t != typ[ny][nx]) nxt.push_back({nx, ny, t, g + 1});
        }
        for (auto [nx, ny, nt, ng] : nxt)
            if (ng < best[idx(nx, ny, nt)]) {
                best[idx(nx, ny, nt)] = ng;
                pq.push({ng + h(nx, ny, nt), ng, nx, ny, nt});
            }
    }
    return -1;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string a, b, c, d;
    in >> a >> b >> c >> d;  // depth: N target: X,Y
    long depth = stol(b);
    int tx = stoi(d.substr(0, d.find(','))), ty = stoi(d.substr(d.find(',') + 1));
    int cap = 2 * max(tx, ty) + 10, ans;
    Grid typ;
    for (;;) {
        typ = build(depth, cap + 1, tx, ty);
        ans = search(typ, cap + 1, tx, ty);
        if (ans >= 0 && ans <= cap) break;
        cap *= 2;
    }
    long sum = 0;
    for (int y = 0; y <= ty; y++) for (int x = 0; x <= tx; x++) sum += typ[y][x];
    cout << sum << "\n" << ans << "\n";
}
