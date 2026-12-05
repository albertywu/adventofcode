// Day 16: Floyd-Warshall distances, then DFS over useful valves recording the best pressure per opened-set bitmask;
// part 2 is the best sum over two disjoint masks (me and the elephant).
#include <bits/stdc++.h>
using namespace std;

vector<vector<int>> d;
vector<int> flow_, useful, best;

void dfs(int pos, int left, int mask, int pressure) {
    if (best[mask] < pressure) best[mask] = pressure;
    for (size_t bi = 0; bi < useful.size(); bi++) {
        int v = useful[bi], t = left - d[pos][v] - 1;
        if (!(mask & (1 << bi)) && t > 0) dfs(v, t, mask | (1 << bi), pressure + t * flow_[v]);
    }
}

vector<int> bestPerMask(int minutes, int start) {
    best.assign(1 << useful.size(), -1);
    dfs(start, minutes, 0, 0);
    return best;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<string> names;
    vector<vector<string>> adj;
    while (getline(f, line)) {
        if (line.rfind("Valve", 0) != 0) continue;
        string name = line.substr(6, 2);
        int fl = stoi(line.substr(line.find('=') + 1));
        size_t p = line.find("valve");
        p = line.find(' ', p) + 1;
        vector<string> a;
        string rest = line.substr(p);
        stringstream ss(rest);
        string tok;
        while (getline(ss, tok, ',')) {
            size_t s = tok.find_first_not_of(' ');
            a.push_back(tok.substr(s, 2));
        }
        names.push_back(name);
        flow_.push_back(fl);
        adj.push_back(a);
    }
    int n = names.size();
    auto idx = [&](const string& s) { return int(find(names.begin(), names.end(), s) - names.begin()); };
    const int INF = 1e9;
    d.assign(n, vector<int>(n, INF));
    for (int i = 0; i < n; i++) {
        d[i][i] = 0;
        for (auto& x : adj[i]) d[i][idx(x)] = 1;
    }
    for (int k = 0; k < n; k++)
        for (int i = 0; i < n; i++)
            for (int j = 0; j < n; j++) d[i][j] = min(d[i][j], d[i][k] + d[k][j]);
    for (int i = 0; i < n; i++) if (flow_[i] > 0) useful.push_back(i);
    int start = idx("AA");
    auto b1 = bestPerMask(30, start);
    printf("%d\n", *max_element(b1.begin(), b1.end()));
    vector<pair<int, int>> b;  // (pressure, mask)
    auto b2 = bestPerMask(26, start);
    for (size_t m = 0; m < b2.size(); m++) if (b2[m] >= 0) b.push_back({b2[m], (int)m});
    sort(b.rbegin(), b.rend());
    int ans = 0;
    for (size_t i = 0; i < b.size(); i++) {
        if (b[i].first * 2 < ans) break;
        for (size_t j = i + 1; j < b.size(); j++) {
            if (b[i].first + b[j].first <= ans) break;
            if (!(b[i].second & b[j].second)) ans = b[i].first + b[j].first;
        }
    }
    printf("%d\n", ans);
}
