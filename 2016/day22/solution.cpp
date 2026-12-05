// Part 1: count viable pairs. Part 2: BFS over (empty node, goal data) positions; huge nodes act as walls.
#include <array>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <map>
#include <queue>
#include <set>
#include <string>
#include <vector>
using namespace std;

struct Node { int size, used, avail; };
using State = array<int, 4>;  // ex, ey, gx, gy

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    map<pair<int, int>, Node> nodes;
    string line;
    int W = 0;
    while (getline(in, line)) {
        int x, y, s, u, a;
        if (sscanf(line.c_str(), "/dev/grid/node-x%d-y%d %dT %dT %dT", &x, &y, &s, &u, &a) == 5) {
            nodes[{x, y}] = {s, u, a};
            W = max(W, x);
        }
    }
    long long pairs = 0;
    for (auto& [pa, a] : nodes)
        for (auto& [pb, b] : nodes)
            if (pa != pb && a.used > 0 && a.used <= b.avail) pairs++;
    printf("%lld\n", pairs);

    int ex = 0, ey = 0, esize = 0;
    for (auto& [p, n] : nodes)
        if (n.used == 0) { ex = p.first; ey = p.second; esize = n.size; }
    State start{ex, ey, W, 0};
    set<State> seen{start};
    queue<pair<State, int>> q;
    q.push({start, 0});
    while (!q.empty()) {
        auto [s, d] = q.front();
        q.pop();
        if (s[2] == 0 && s[3] == 0) { printf("%d\n", d); return 0; }
        const int dx[] = {1, -1, 0, 0}, dy[] = {0, 0, 1, -1};
        for (int k = 0; k < 4; k++) {
            int nx = s[0] + dx[k], ny = s[1] + dy[k];
            auto it = nodes.find({nx, ny});
            if (it == nodes.end() || it->second.used > esize) continue;
            State ns{nx, ny, s[2], s[3]};
            if (nx == s[2] && ny == s[3]) { ns[2] = s[0]; ns[3] = s[1]; }
            if (seen.insert(ns).second) q.push({ns, d + 1});
        }
    }
}
