// Dijkstra over burrow states (hallway + 4 room stacks). Moves: room top -> hallway stop, or hallway -> its own room
// (only when that room holds no strangers); entering a room is always taken greedily since it is never worse.
#include <algorithm>
#include <array>
#include <fstream>
#include <iostream>
#include <map>
#include <queue>
#include <string>
#include <vector>
using namespace std;

const int COST[4] = {1, 10, 100, 1000};
const int DOORS[4] = {2, 4, 6, 8};
const int STOPS[7] = {0, 1, 3, 5, 7, 9, 10};

// Unused room slots stay zero so equal states compare equal.
struct State {
    array<int, 11> hall;  // -1 empty
    array<array<int, 4>, 4> rooms;  // listed bottom -> top
    array<int, 4> n;
    bool operator<(const State& o) const { return tie(hall, rooms, n) < tie(o.hall, o.rooms, o.n); }
};

int solve(const State& start, int depth) {
    map<State, int> best;
    best[start] = 0;
    typedef pair<int, State> Item;
    auto cmp = [](const Item& a, const Item& b) { return a.first > b.first; };
    priority_queue<Item, vector<Item>, decltype(cmp)> pq(cmp);
    pq.push({0, start});
    while (!pq.empty()) {
        auto [c, s] = pq.top();
        pq.pop();
        if (best[s] < c) continue;
        bool done = true;
        for (int r = 0; r < 4; r++) {
            if (s.n[r] != depth) done = false;
            for (int k = 0; k < s.n[r]; k++)
                if (s.rooms[r][k] != r) done = false;
        }
        if (done) return c;
        vector<pair<int, State>> nxt;
        for (int i = 0; i < 11 && nxt.empty(); i++) {
            if (s.hall[i] < 0) continue;
            int t = s.hall[i];
            bool ok = true;
            for (int k = 0; k < s.n[t]; k++)
                if (s.rooms[t][k] != t) ok = false;
            int lo = min(i, DOORS[t]), hi = max(i, DOORS[t]);
            for (int k = lo; k <= hi; k++)
                if (k != i && s.hall[k] >= 0) ok = false;
            if (!ok) continue;
            State ns = s;
            ns.hall[i] = -1;
            ns.rooms[t][ns.n[t]++] = t;
            nxt.push_back({c + (hi - lo + depth - s.n[t]) * COST[t], ns});
        }
        if (nxt.empty()) {
            for (int r = 0; r < 4; r++) {
                int n = s.n[r];
                bool mixed = false;
                for (int k = 0; k < n; k++)
                    if (s.rooms[r][k] != r) mixed = true;
                if (!mixed) continue;
                int t = s.rooms[r][n - 1];
                for (int j : STOPS) {
                    int lo = min(j, DOORS[r]), hi = max(j, DOORS[r]);
                    bool ok = true;
                    for (int k = lo; k <= hi; k++)
                        if (s.hall[k] >= 0) ok = false;
                    if (!ok) continue;
                    State ns = s;
                    ns.hall[j] = t;
                    ns.rooms[r][n - 1] = 0;
                    ns.n[r]--;
                    nxt.push_back({c + (hi - lo + depth - n + 1) * COST[t], ns});
                }
            }
        }
        for (auto& [nc, ns] : nxt) {
            auto it = best.find(ns);
            if (it == best.end() || nc < it->second) {
                best[ns] = nc;
                pq.push({nc, ns});
            }
        }
    }
    return -1;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines;
    string line;
    while (getline(in, line)) lines.push_back(line);
    int rows[2][4];
    for (int n = 0; n < 2; n++)
        for (int i = 0; i < 4; i++) rows[n][i] = lines[2 + n][DOORS[i] + 1] - 'A';
    int extra[4][2] = {{3, 3}, {2, 1}, {1, 0}, {0, 2}};
    State s2{}, s4{};
    s2.hall.fill(-1);
    s4.hall.fill(-1);
    for (int i = 0; i < 4; i++) {
        s2.rooms[i] = {rows[1][i], rows[0][i], 0, 0};
        s2.n[i] = 2;
        s4.rooms[i] = {rows[1][i], extra[i][1], extra[i][0], rows[0][i]};
        s4.n[i] = 4;
    }
    cout << solve(s2, 2) << "\n" << solve(s4, 4) << "\n";
}
