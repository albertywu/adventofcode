#include <algorithm>
#include <array>
#include <cmath>
#include <deque>
#include <fstream>
#include <iostream>
#include <map>
#include <set>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

using namespace std;
using Adj = map<long long, set<long long>>;

// The 8 rotations/flips of the grid as (row, col) -> (x, y) linear maps.
const array<array<long long, 4>, 8> ORIENTS = {{{1, 0, 0, 1}, {0, 1, 1, 0}, {-1, 0, 0, 1}, {0, -1, 1, 0},
                                                {1, 0, 0, -1}, {0, 1, -1, 0}, {-1, 0, 0, -1}, {0, -1, -1, 0}}};

Adj parse(const string& path) {
    ifstream in(path);
    if (!in) throw runtime_error("cannot read " + path);
    Adj adj;
    string line;
    while (in >> line) {
        auto dash = line.find('-');
        long long a = stoll(line.substr(0, dash));
        stringstream rest(line.substr(dash + 1));
        string tok;
        while (getline(rest, tok, ',')) {
            long long b = stoll(tok);
            adj[a].insert(b);
            adj[b].insert(a);
        }
    }
    return adj;
}

map<long long, long long> bfs(const Adj& adj, long long s) {
    map<long long, long long> d{{s, 0}};
    deque<long long> q{s};
    while (!q.empty()) {
        long long u = q.front();
        q.pop_front();
        for (long long v : adj.at(u))
            if (!d.count(v)) {
                d[v] = d[u] + 1;
                q.push_back(v);
            }
    }
    return d;
}

// Map each light to (row, col) by distances from two corners on one side.
map<long long, pair<long long, long long>> layout(const Adj& adj, long long& n) {
    n = llround(sqrt((double)adj.size()));
    vector<long long> corners;
    for (auto& [k, v] : adj)
        if (v.size() == 2) corners.push_back(k);
    sort(corners.begin(), corners.end());
    auto d0 = bfs(adj, corners[0]);
    long long c1 = *find_if(corners.begin(), corners.end(), [&](long long c) { return d0[c] == n - 1; });
    auto d1 = bfs(adj, c1);
    map<long long, pair<long long, long long>> pos;
    for (auto& [k, v] : adj) {
        long long r = (d0[k] + d1[k] - (n - 1)) / 2;
        pos[k] = {r, d0[k] - r};
    }
    return pos;
}

string place(map<long long, pair<long long, long long>>& pos, const vector<array<long long, 3>>& anchors, long long target) {
    for (auto& o : ORIENTS) {
        auto f = [&](pair<long long, long long> p) {
            return make_pair(o[0] * p.first + o[1] * p.second, o[2] * p.first + o[3] * p.second);
        };
        auto [fx, fy] = f(pos[anchors[0][0]]);
        long long tx = anchors[0][1] - fx, ty = anchors[0][2] - fy;
        bool ok = true;
        for (auto& an : anchors) {
            auto [px, py] = f(pos[an[0]]);
            if (px + tx != an[1] || py + ty != an[2]) ok = false;
        }
        if (ok) {
            auto [x, y] = f(pos[target]);
            return to_string(x + tx) + "," + to_string(y + ty);
        }
    }
    throw runtime_error("no orientation fits the anchors");
}

int main(int argc, char** argv) {
    string path = argc > 1 ? argv[1] : "input.txt";
    // Part 2 anchors (light ID -> x,y) and the light to locate; argv overrides them.
    vector<array<long long, 3>> anchors = {{1, 47, 30}, {2, 29, 59}, {3, 56, 35}};
    long long target = 2026;
    if (argc >= 6) {
        for (int i = 0; i < 3; i++) {
            string s = argv[2 + i];
            auto comma = s.find(',');
            anchors[i] = {i + 1, stoll(s.substr(0, comma)), stoll(s.substr(comma + 1))};
        }
        target = stoll(argv[5]);
    }
    Adj adj = parse(path);
    long long n;
    auto pos = layout(adj, n);
    long long h = (n - 1) / 2;
    for (auto& [k, p] : pos)
        if (p == make_pair(h, h)) cout << k << "\n";
    cout << place(pos, anchors, target) << "\n";
}
