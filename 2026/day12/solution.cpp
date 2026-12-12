// The workshop is self-similar: a block of level k is a template grid of level k-1
// blocks, and a level-0 block is a mundane room with one doorway in the middle of each side.
// In this input, along every side of every template only the middle sub-block's outward
// doorway connects to anything inside its block, so every block behaves like a room with
// four central doorways. Summarise a block by the 4x4 shortest distances between its
// doorways (Dijkstra over the template grid of sub-block summaries, 1 step between
// neighbouring blocks) and build up level by level. The workshop is room T after 8
// expansions plus the mundane step: level 9. Day 12 part 2 is the free final star.
#include <array>
#include <climits>
#include <deque>
#include <fstream>
#include <functional>
#include <iostream>
#include <map>
#include <queue>
#include <sstream>
#include <stdexcept>
#include <string>
#include <tuple>
#include <vector>

using namespace std;
using ll = long long;
using Summary = array<array<ll, 4>, 4>;

const int LEVELS = 9;
const ll INF = LLONG_MAX / 4;
// Sides in order U, L, D, R: dr, dc, opposite side.
const int STEP[4][3] = {{-1, 0, 2}, {0, -1, 3}, {1, 0, 0}, {0, 1, 1}};

struct Room {
    vector<string> tpl, mundane;
};

map<char, Room> parse(const string& path) {
    ifstream in(path);
    if (!in) throw runtime_error("cannot read " + path);
    map<char, Room> rooms;
    string line;
    char name = 0;
    int block = 0;
    while (getline(in, line)) {
        if (line.rfind("Room \"", 0) == 0) {
            name = line[6];
            block = -1;  // the blank line after the header starts block 0
        } else if (line.empty()) {
            block++;
        } else {
            (block == 0 ? rooms[name].tpl : rooms[name].mundane).push_back(line);
        }
    }
    return rooms;
}

pair<int, int> sideCell(int n, int side, int i) {
    switch (side) {
        case 0: return {0, i};
        case 1: return {i, 0};
        case 2: return {n - 1, i};
    }
    return {i, n - 1};
}

// 4x4 doorway distances inside one mundane room (BFS from each doorway).
Summary mundaneSummary(const vector<string>& g) {
    int n = g.size();
    array<pair<int, int>, 4> door;
    for (int s = 0; s < 4; s++) {
        int count = 0;
        for (int i = 0; i < n; i++) {
            auto [r, c] = sideCell(n, s, i);
            if (g[r][c] == '.') {
                door[s] = {r, c};
                count++;
            }
        }
        if (count != 1) throw runtime_error("expected one doorway per side");
    }
    Summary out;
    for (int a = 0; a < 4; a++) {
        vector<ll> dist(n * n, -1);
        deque<pair<int, int>> q{door[a]};
        dist[door[a].first * n + door[a].second] = 0;
        while (!q.empty()) {
            auto [r, c] = q.front();
            q.pop_front();
            for (auto& st : STEP) {
                int nr = r + st[0], nc = c + st[1];
                if (nr >= 0 && nr < n && nc >= 0 && nc < n && g[nr][nc] == '.' && dist[nr * n + nc] < 0) {
                    dist[nr * n + nc] = dist[r * n + c] + 1;
                    q.push_back({nr, nc});
                }
            }
        }
        for (int b = 0; b < 4; b++) {
            ll d = dist[door[b].first * n + door[b].second];
            out[a][b] = d < 0 ? INF : d;
        }
    }
    return out;
}

bool live(const Summary& s, int side) {
    for (int b = 0; b < 4; b++)
        if (b != side && s[side][b] < INF) return true;
    return false;
}

map<char, Summary> nextLevel(const map<char, Room>& rooms, map<char, Summary>& prev) {
    map<char, Summary> out;
    for (auto& [name, room] : rooms) {
        const auto& tpl = room.tpl;
        int n = tpl.size(), mid = n / 2;
        for (int side = 0; side < 4; side++)  // only the middle doorway of each side may lead inside
            for (int i = 0; i < n; i++) {
                auto [r, c] = sideCell(n, side, i);
                if (i != mid && live(prev[tpl[r][c]], side))
                    throw runtime_error("a non-middle doorway is open; this method does not apply");
            }
        auto key = [&](int r, int c, int s) { return (r * n + c) * 4 + s; };
        array<int, 4> port;
        for (int s = 0; s < 4; s++) {
            auto [r, c] = sideCell(n, s, mid);
            port[s] = key(r, c, s);
        }
        Summary res;
        for (int a = 0; a < 4; a++) {
            vector<ll> dist(n * n * 4, INF);
            priority_queue<pair<ll, int>, vector<pair<ll, int>>, greater<>> pq;
            dist[port[a]] = 0;
            pq.push({0, port[a]});
            while (!pq.empty()) {
                auto [d, u] = pq.top();
                pq.pop();
                if (d > dist[u]) continue;
                int s = u % 4, r = u / 4 / n, c = u / 4 % n;
                auto relax = [&](int v, ll w) {
                    if (d + w < dist[v]) {
                        dist[v] = d + w;
                        pq.push({d + w, v});
                    }
                };
                const auto& m = prev[tpl[r][c]][s];
                for (int b = 0; b < 4; b++)
                    if (b != s && m[b] < INF) relax(key(r, c, b), m[b]);
                int nr = r + STEP[s][0], nc = c + STEP[s][1];
                if (nr >= 0 && nr < n && nc >= 0 && nc < n) relax(key(nr, nc, STEP[s][2]), 1);
            }
            for (int b = 0; b < 4; b++) res[a][b] = dist[port[b]];
        }
        out[name] = res;
    }
    return out;
}

int main(int argc, char** argv) {
    auto rooms = parse(argc > 1 ? argv[1] : "input.txt");
    map<char, Summary> summary;
    for (auto& [name, room] : rooms) summary[name] = mundaneSummary(room.mundane);
    for (int i = 0; i < LEVELS; i++) summary = nextLevel(rooms, summary);
    cout << summary['T'][1][3] << "\n*\n";  // L -> R
}
