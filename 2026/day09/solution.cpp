// Every non-# tile is a trace with exactly two connections. Model each pair of
// neighbouring trace tiles as an edge that is on, off or unknown, and propagate:
//   - a tile with two on edges turns its other edges off;
//   - a tile whose on + unknown edges number exactly two turns them all on.
// A tile's shape is known once all its edges are known.
// Part 1 uses only those rules. Part 2 also needs one closed loop through every tile:
// an edge joining the two ends of the same path is off unless it closes the full
// loop. If propagation stalls, branch on an edge (undoing through a trail).
#include <array>
#include <fstream>
#include <iostream>
#include <map>
#include <stdexcept>
#include <string>
#include <vector>

using namespace std;
using ll = long long;

const int UP = 1, RIGHT = 2, DOWN = 4, LEFT = 8;
const map<char, int> SHAPES = {{'|', UP | DOWN}, {'-', LEFT | RIGHT}, {'F', DOWN | RIGHT},
                               {'7', DOWN | LEFT}, {'L', UP | RIGHT}, {'J', UP | LEFT}};
const map<int, ll> COST = {{UP | DOWN, 2}, {LEFT | RIGHT, 3}, {DOWN | RIGHT, 5},
                           {DOWN | LEFT, 7}, {UP | RIGHT, 11}, {UP | LEFT, 13}};

struct Contradiction {};

struct Board {
    bool loop;
    int n = 0, on = 0;
    vector<pair<int, int>> pos;
    vector<int> eu, ev, edir, state, endp;  // endp: for a path endpoint, the other endpoint
    vector<vector<int>> inc;
    vector<array<int, 3>> trail;  // {0, e, _}: edge reset; {1, _, _}: on--; {2, a, b}: endp[a] = b
    vector<int> queue;

    Board(const vector<string>& grid, bool loop_) : loop(loop_) {
        map<pair<int, int>, int> cid;
        for (int r = 0; r < (int)grid.size(); r++)
            for (int c = 0; c < (int)grid[r].size(); c++)
                if (grid[r][c] != '#') {
                    cid[{r, c}] = pos.size();
                    pos.push_back({r, c});
                }
        n = pos.size();
        inc.assign(n, {});
        for (int i = 0; i < n; i++) {
            auto [r, c] = pos[i];
            int dirs[2][3] = {{RIGHT, 0, 1}, {DOWN, 1, 0}};
            for (auto& d : dirs) {
                auto it = cid.find({r + d[1], c + d[2]});
                if (it != cid.end()) {
                    int e = eu.size();
                    eu.push_back(i);
                    ev.push_back(it->second);
                    edir.push_back(d[0]);
                    inc[i].push_back(e);
                    inc[it->second].push_back(e);
                }
            }
        }
        state.assign(eu.size(), -1);
        endp.resize(n);
        for (int i = 0; i < n; i++) endp[i] = i;
        for (int i = 0; i < n; i++) {
            auto [r, c] = pos[i];
            auto it = SHAPES.find(grid[r][c]);
            if (it != SHAPES.end()) {
                int have = 0;
                for (int e : vector<int>(inc[i])) {
                    int d = direction(e, i);
                    have |= d;
                    set(e, it->second & d ? 1 : 0);
                }
                if (it->second & ~have) throw runtime_error("fixed tile points at an obstruction");
            }
            queue.push_back(i);
        }
        propagate();
    }

    int direction(int e, int x) const { return x == eu[e] ? edir[e] : (edir[e] == RIGHT ? LEFT : UP); }

    void set(int e, int val) {
        if (state[e] == val) return;
        if (state[e] != -1) throw Contradiction{};
        state[e] = val;
        trail.push_back({0, e, 0});
        int u = eu[e], v = ev[e];
        if (val == 1) {
            on++;
            trail.push_back({1, 0, 0});
            if (loop) {
                int a = endp[u], b = endp[v];
                if (a == v) {  // this edge closes a loop: it must be the whole board
                    if (on != n) throw Contradiction{};
                } else {
                    trail.push_back({2, a, endp[a]});
                    trail.push_back({2, b, endp[b]});
                    endp[a] = b;
                    endp[b] = a;
                    if (on + 1 != n)  // joining a and b now would close a short loop
                        for (int f : vector<int>(inc[a]))
                            if (state[f] == -1 && (eu[f] == b || ev[f] == b)) set(f, 0);
                }
            }
        }
        queue.push_back(u);
        queue.push_back(v);
    }

    void propagate() {
        while (!queue.empty()) {
            int x = queue.back();
            queue.pop_back();
            int cnt_on = 0, unknown = 0;
            for (int e : inc[x]) {
                cnt_on += state[e] == 1;
                unknown += state[e] == -1;
            }
            if (cnt_on > 2 || cnt_on + unknown < 2) throw Contradiction{};
            if (unknown && (cnt_on == 2 || cnt_on + unknown == 2)) {
                int val = cnt_on == 2 ? 0 : 1;
                for (int e : vector<int>(inc[x]))
                    if (state[e] == -1) set(e, val);
            }
        }
    }

    void undo(size_t mark) {
        queue.clear();
        while (trail.size() > mark) {
            auto t = trail.back();
            trail.pop_back();
            if (t[0] == 0) state[t[1]] = -1;
            else if (t[0] == 1) on--;
            else endp[t[1]] = t[2];
        }
    }

    // Depth-first search over unknown edges until every tile has its two edges.
    bool search() {
        int e = -1;
        for (int i = 0; i < (int)state.size(); i++)
            if (state[i] == -1) {
                e = i;
                break;
            }
        if (e < 0) return on == n;
        for (int val : {1, 0}) {
            size_t mark = trail.size();
            try {
                set(e, val);
                propagate();
                if (search()) return true;
            } catch (Contradiction&) {
            }
            undo(mark);
        }
        return false;
    }

    ll printTime() const {
        ll total = 0;
        for (int i = 0; i < n; i++) {
            int mask = 0;
            bool known = true;
            for (int e : inc[i]) {
                if (state[e] == -1) known = false;
                else if (state[e] == 1) mask |= direction(e, i);
            }
            if (known) total += COST.at(mask) * (1 + pos[i].first + 1000LL * pos[i].second);
        }
        return total;
    }
};

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    if (!in) throw runtime_error("cannot read input");
    vector<string> grid;
    string line;
    while (getline(in, line))
        if (!line.empty()) grid.push_back(line);
    cout << Board(grid, false).printTime() << "\n";
    Board full(grid, true);
    if (!full.search()) throw runtime_error("no single loop");
    cout << full.printTime() << "\n";
}
