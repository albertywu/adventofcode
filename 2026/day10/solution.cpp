// Each robot lives in its own walled-off section of the region, with its own shelter.
// Part 1: robots move independently, so the answer per region is a min-cost assignment of
// robots to shelters by maze distance (bitmask DP).
// Part 2: one broadcast moves every robot, so search the joint state (one cell per robot)
// with A*. The heuristic is the largest exact broadcast distance of any 3 robots (or all
// of them, if fewer): a reverse BFS over those robots' joint states. It never
// overestimates, because the full group needs at least as many instructions as any subset.
#include <algorithm>
#include <array>
#include <climits>
#include <cmath>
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
#include <unordered_map>
#include <vector>

using namespace std;
using ll = long long;
using Pt = pair<int, int>;

const int DR[4] = {-1, 1, 0, 0}, DC[4] = {0, 0, -1, 1};
const int SUBSET = 3;

map<Pt, int> bfs(const vector<string>& g, Pt s) {
    map<Pt, int> dist{{s, 0}};
    deque<Pt> q{s};
    while (!q.empty()) {
        auto [r, c] = q.front();
        q.pop_front();
        for (int d = 0; d < 4; d++) {
            int nr = r + DR[d], nc = c + DC[d];
            if (nr >= 0 && nr < (int)g.size() && nc >= 0 && nc < (int)g[0].size() && g[nr][nc] != '#' &&
                !dist.count({nr, nc})) {
                dist[{nr, nc}] = dist[{r, c}] + 1;
                q.push_back({nr, nc});
            }
        }
    }
    return dist;
}

vector<Pt> find(const vector<string>& g, char ch) {
    vector<Pt> out;
    for (int r = 0; r < (int)g.size(); r++)
        for (int c = 0; c < (int)g[r].size(); c++)
            if (g[r][c] == ch) out.push_back({r, c});
    return out;
}

// Fewest single-robot instructions: min-cost robot -> shelter assignment.
ll assignmentCost(const vector<string>& g) {
    auto shelters = find(g, 'S');
    map<int, ll> dp{{0, 0}};
    for (auto rb : find(g, '@')) {
        auto dist = bfs(g, rb);
        map<int, ll> nxt;
        for (auto& [mask, v] : dp)
            for (int j = 0; j < (int)shelters.size(); j++) {
                auto it = dist.find(shelters[j]);
                if (it == dist.end() || (mask >> j & 1)) continue;
                int m = mask | 1 << j;
                if (!nxt.count(m) || v + it->second < nxt[m]) nxt[m] = v + it->second;
            }
        dp = nxt;
    }
    ll best = LLONG_MAX;
    for (auto& [m, v] : dp) best = min(best, v);
    return best;
}

struct Section {
    int start, shelter = -1, size;
    vector<array<int, 4>> trans;
};

// Per robot: its section with cells numbered from 0.
vector<Section> sections(const vector<string>& g) {
    vector<Section> out;
    for (auto rb : find(g, '@')) {
        vector<Pt> cells;
        for (auto& [p, d] : bfs(g, rb)) cells.push_back(p);  // map keys are already sorted
        map<Pt, int> idx;
        for (int i = 0; i < (int)cells.size(); i++) idx[cells[i]] = i;
        Section s;
        s.start = idx[rb];
        s.size = cells.size();
        for (int i = 0; i < (int)cells.size(); i++) {
            array<int, 4> t;
            for (int d = 0; d < 4; d++) {
                auto it = idx.find({cells[i].first + DR[d], cells[i].second + DC[d]});
                t[d] = it == idx.end() ? i : it->second;
            }
            s.trans.push_back(t);
            if (g[cells[i].first][cells[i].second] == 'S') {
                if (s.shelter >= 0) throw runtime_error("expected one shelter per robot section");
                s.shelter = i;
            }
        }
        out.push_back(s);
    }
    return out;
}

ll encode(const vector<int>& values, const vector<int>& sizes) {
    ll v = 0;
    for (size_t i = 0; i < values.size(); i++) v = v * sizes[i] + values[i];
    return v;
}

vector<vector<int>> combinations(int n, int k) {
    vector<vector<int>> out;
    vector<int> cur;
    function<void(int)> rec = [&](int start) {
        if ((int)cur.size() == k) {
            out.push_back(cur);
            return;
        }
        for (int i = start; i < n; i++) {
            cur.push_back(i);
            rec(i + 1);
            cur.pop_back();
        }
    };
    rec(0);
    return out;
}

struct Table {
    vector<int> sub, sizes;
    vector<int> dist;
};

// Exact broadcast distance to the goal for every joint state of the robots in sub.
Table subsetTable(const vector<Section>& secs, const vector<int>& sub) {
    vector<int> sizes;
    int n = 1;
    for (int k : sub) {
        sizes.push_back(secs[k].size);
        n *= secs[k].size;
    }
    vector<vector<int>> preds(n);
    vector<int> state(sub.size()), moved(sub.size());
    for (int v = 0; v < n; v++) {
        int rest = v;
        for (int i = sizes.size() - 1; i >= 0; i--) {
            state[i] = rest % sizes[i];
            rest /= sizes[i];
        }
        for (int d = 0; d < 4; d++) {
            for (size_t i = 0; i < sub.size(); i++) moved[i] = secs[sub[i]].trans[state[i]][d];
            preds[encode(moved, sizes)].push_back(v);
        }
    }
    vector<int> dist(n, -1);
    for (size_t i = 0; i < sub.size(); i++) moved[i] = secs[sub[i]].shelter;
    int goal = encode(moved, sizes);
    dist[goal] = 0;
    vector<int> q{goal};
    for (size_t i = 0; i < q.size(); i++)
        for (int u : preds[q[i]])
            if (dist[u] < 0) {
                dist[u] = dist[q[i]] + 1;
                q.push_back(u);
            }
    return {sub, sizes, dist};
}

// Fewest broadcast instructions: A* over joint robot positions.
ll broadcastCost(const vector<string>& g) {
    auto secs = sections(g);
    int k = secs.size();
    vector<int> sizes;
    double total = 1;
    for (auto& s : secs) {
        sizes.push_back(s.size);
        total *= s.size;
    }
    if (total >= pow(2.0, 63)) throw runtime_error("joint state does not fit in 64 bits");
    vector<Table> tables;
    for (auto& sub : combinations(k, min(SUBSET, k))) tables.push_back(subsetTable(secs, sub));
    const int UNREACHABLE = 1 << 30;
    auto h = [&](const vector<int>& state) {
        int best = 0;
        vector<int> tmp;
        for (auto& t : tables) {
            tmp.clear();
            for (int i : t.sub) tmp.push_back(state[i]);
            int d = t.dist[encode(tmp, t.sizes)];
            best = max(best, d < 0 ? UNREACHABLE : d);
        }
        return best;
    };
    vector<int> start, goal;
    for (auto& s : secs) {
        start.push_back(s.start);
        goal.push_back(s.shelter);
    }
    ll goalKey = encode(goal, sizes);
    unordered_map<ll, int> bestG{{encode(start, sizes), 0}};
    using Item = tuple<int, int, vector<int>>;
    priority_queue<Item, vector<Item>, greater<Item>> pq;
    pq.push({h(start), 0, start});
    while (!pq.empty()) {
        auto [f, gc, state] = pq.top();
        pq.pop();
        ll key = encode(state, sizes);
        if (bestG[key] != gc) continue;
        if (key == goalKey) return gc;
        for (int d = 0; d < 4; d++) {
            vector<int> nxt(k);
            for (int i = 0; i < k; i++) nxt[i] = secs[i].trans[state[i]][d];
            ll nk = encode(nxt, sizes);
            auto it = bestG.find(nk);
            if (it == bestG.end() || gc + 1 < it->second) {
                bestG[nk] = gc + 1;
                pq.push({gc + 1 + h(nxt), gc + 1, nxt});
            }
        }
    }
    throw runtime_error("robots can never all be sheltered");
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    if (!in) throw runtime_error("cannot read input");
    vector<vector<string>> regions(1);
    string line;
    while (getline(in, line)) {
        if (line.empty()) {
            if (!regions.back().empty()) regions.push_back({});
        } else {
            regions.back().push_back(line);
        }
    }
    if (regions.back().empty()) regions.pop_back();
    ll p1 = 1, p2 = 1;
    for (auto& g : regions) {
        p1 *= assignmentCost(g);
        p2 *= broadcastCost(g);
    }
    cout << p1 << "\n" << p2 << "\n";
}
