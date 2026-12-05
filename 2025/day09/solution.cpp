// Part 1: max rectangle over all red pairs. Part 2: compress coordinates (breakpoints at v and v+1, so every
// cell is uniformly green or not), classify each cell by its corner tile (on the loop, or inside by ray casting),
// prefix-sum the non-green cells; a rectangle is valid iff it covers zero of them.
#include <algorithm>
#include <array>
#include <fstream>
#include <iostream>
#include <string>
#include <unordered_map>
#include <vector>
using namespace std;
typedef long long ll;

static void uniq(vector<ll>& v, unordered_map<ll, int>& idx) {
    sort(v.begin(), v.end());
    v.erase(unique(v.begin(), v.end()), v.end());
    for (int i = 0; i < (int)v.size(); i++) idx[v[i]] = i;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<pair<ll, ll>> pts;
    string line;
    while (getline(in, line)) {
        auto c = line.find(',');
        if (c == string::npos) continue;
        pts.push_back({stoll(line.substr(0, c)), stoll(line.substr(c + 1))});
    }
    int n = pts.size();
    vector<ll> xs, ys;
    for (auto& p : pts) {
        xs.push_back(p.first); xs.push_back(p.first + 1);
        ys.push_back(p.second); ys.push_back(p.second + 1);
    }
    unordered_map<ll, int> xi, yi;
    uniq(xs, xi);
    uniq(ys, yi);
    int W = xs.size() - 1, H = ys.size() - 1;

    vector<vector<char>> green(H, vector<char>(W, 0));
    vector<array<ll, 3>> vert;
    for (int k = 0; k < n; k++) {
        auto [ax, ay] = pts[k];
        auto [bx, by] = pts[(k + 1) % n];
        ll x0 = min(ax, bx), x1 = max(ax, bx), y0 = min(ay, by), y1 = max(ay, by);
        if (ax == bx) vert.push_back({ax, y0, y1});
        for (int cy = yi[y0]; cy < yi[y1 + 1]; cy++)
            for (int cx = xi[x0]; cx < xi[x1 + 1]; cx++) green[cy][cx] = 1;
    }
    for (int cy = 0; cy < H; cy++) {
        ll y = ys[cy];
        vector<ll> cross;
        for (auto& e : vert)
            if (e[1] <= y && y < e[2]) cross.push_back(e[0]);
        sort(cross.begin(), cross.end());
        size_t k = 0;
        bool inside = false;
        for (int cx = 0; cx < W; cx++) {
            while (k < cross.size() && cross[k] < xs[cx]) { inside = !inside; k++; }
            if (inside) green[cy][cx] = 1;
        }
    }

    vector<vector<int>> pre(H + 1, vector<int>(W + 1, 0));
    for (int y = 0; y < H; y++)
        for (int x = 0; x < W; x++)
            pre[y + 1][x + 1] = pre[y][x + 1] + pre[y + 1][x] - pre[y][x] + (green[y][x] ? 0 : 1);
    auto bad = [&](ll x0, ll x1, ll y0, ll y1) {
        int a = xi[x0], b = xi[x1 + 1], c = yi[y0], d = yi[y1 + 1];
        return pre[d][b] - pre[c][b] - pre[d][a] + pre[c][a];
    };

    ll p1 = 0, p2 = 0;
    for (int i = 0; i < n; i++)
        for (int j = i + 1; j < n; j++) {
            ll x0 = min(pts[i].first, pts[j].first), x1 = max(pts[i].first, pts[j].first);
            ll y0 = min(pts[i].second, pts[j].second), y1 = max(pts[i].second, pts[j].second);
            ll a = (x1 - x0 + 1) * (y1 - y0 + 1);
            p1 = max(p1, a);
            if (a > p2 && bad(x0, x1, y0, y1) == 0) p2 = a;
        }
    cout << p1 << "\n" << p2 << "\n";
}
