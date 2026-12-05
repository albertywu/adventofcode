// Day 25: find the 3-edge cut with unit-capacity max-flow (BFS augmenting paths) from a fixed source to every other node.
// A sink on the far side has max flow exactly 3; the residual-reachable set from the source is then one component. Part 2 is the free star.
#include <bits/stdc++.h>
using namespace std;

vector<vector<int>> adj;
vector<int> to_;
int n;

pair<int, int> maxFlow(int s, int t, int limit) {
    vector<int> res(to_.size(), 1);
    int flow = 0;
    while (flow < limit) {
        vector<int> prev(n, -2);
        prev[s] = -1;
        vector<int> q = {s};
        for (size_t h = 0; h < q.size() && prev[t] == -2; h++) {
            int u = q[h];
            for (int e : adj[u])
                if (res[e] > 0 && prev[to_[e]] == -2) { prev[to_[e]] = e; q.push_back(to_[e]); }
        }
        if (prev[t] == -2) return {flow, (int)count_if(prev.begin(), prev.end(), [](int p) { return p != -2; })};
        for (int v = t; v != s; v = to_[prev[v] ^ 1]) { res[prev[v]]--; res[prev[v] ^ 1]++; }
        flow++;
    }
    return {flow, 0};
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    map<string, int> ids;
    auto nid = [&](const string& s) { return ids.emplace(s, (int)ids.size()).first->second; };
    vector<pair<int, int>> edges;
    string line;
    while (getline(in, line)) {
        if (line.empty()) continue;
        stringstream ss(line);
        string name, other;
        ss >> name;
        name.pop_back();  // trailing ':'
        int a = nid(name);
        while (ss >> other) edges.push_back({a, nid(other)});
    }
    n = ids.size();
    adj.assign(n, {});
    for (auto [a, b] : edges)
        for (auto [u, v] : {pair{a, b}, pair{b, a}}) { adj[u].push_back(to_.size()); to_.push_back(v); }
    for (int t = 1; t < n; t++) {
        auto [flow, size] = maxFlow(0, t, 4);
        if (flow == 3) { printf("%d\n", size * (n - size)); break; }
    }
    printf("*\n");
}
