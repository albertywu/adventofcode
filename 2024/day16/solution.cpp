// Dijkstra over (cell, direction) states from S and, on the reversed graph, from E.
// Part 2 counts tiles whose forward + backward distance sums to the best score.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
const ll INF = 1LL << 60;
const int DY[4] = {0, 1, 0, -1}, DX[4] = {1, 0, -1, 0};
vector<string> g;
int W;

vector<ll> dijkstra(vector<array<int, 3>> starts, bool reverse) {
    vector<ll> dist(g.size() * W * 4, INF);
    priority_queue<array<ll, 4>, vector<array<ll, 4>>, greater<>> pq;
    for (auto& s : starts) pq.push({0, s[0], s[1], s[2]});
    while (!pq.empty()) {
        auto [c, y, x, d] = pq.top(); pq.pop();
        ll k = (y * W + x) * 4 + d;
        if (dist[k] != INF) continue;
        dist[k] = c;
        int dy = DY[d], dx = DX[d];
        if (reverse) dy = -dy, dx = -dx;
        int ny = y + dy, nx = x + dx;
        if (g[ny][nx] != '#') pq.push({c + 1, ny, nx, d});
        pq.push({c + 1000, y, x, (d + 1) % 4});
        pq.push({c + 1000, y, x, (d + 3) % 4});
    }
    return dist;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (f >> line) g.push_back(line);
    W = g[0].size();
    int sy = 0, sx = 0, ey = 0, ex = 0;
    for (int y = 0; y < (int)g.size(); y++)
        for (int x = 0; x < W; x++) {
            if (g[y][x] == 'S') sy = y, sx = x;
            if (g[y][x] == 'E') ey = y, ex = x;
        }
    auto fwd = dijkstra({{sy, sx, 0}}, false);
    ll best = INF;
    for (int d = 0; d < 4; d++) best = min(best, fwd[(ey * W + ex) * 4 + d]);
    auto bwd = dijkstra({{ey, ex, 0}, {ey, ex, 1}, {ey, ex, 2}, {ey, ex, 3}}, true);
    set<size_t> tiles;
    for (size_t k = 0; k < fwd.size(); k++)
        if (fwd[k] < INF && bwd[k] < INF && fwd[k] + bwd[k] == best) tiles.insert(k / 4);
    printf("%lld\n%zu\n", best, tiles.size());
}
