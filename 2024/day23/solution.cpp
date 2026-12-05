// Part 1: count triangles containing a node starting with 't'. Part 2: maximum clique via Bron-Kerbosch with pivoting.
#include <bits/stdc++.h>
using namespace std;
typedef set<int> S;
vector<S> adj;
vector<string> names;
vector<int> best;

S inter(const S& a, const S& b) {
    S out;
    set_intersection(a.begin(), a.end(), b.begin(), b.end(), inserter(out, out.begin()));
    return out;
}

void bk(vector<int>& r, S p, S x) {
    if (p.empty() && x.empty()) {
        if (r.size() > best.size()) best = r;
        return;
    }
    int u = -1, ub = -1;
    for (const S* st : {&p, &x})
        for (int v : *st) {
            int k = inter(adj[v], p).size();
            if (k > ub) { ub = k; u = v; }
        }
    vector<int> cand;
    for (int v : p) if (!adj[u].count(v)) cand.push_back(v);
    for (int v : cand) {
        r.push_back(v);
        bk(r, inter(p, adj[v]), inter(x, adj[v]));
        r.pop_back();
        p.erase(v);
        x.insert(v);
    }
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    map<string, int> id;
    auto get = [&](const string& n) {
        auto it = id.find(n);
        if (it != id.end()) return it->second;
        id[n] = names.size();
        names.push_back(n);
        adj.emplace_back();
        return (int)names.size() - 1;
    };
    string line;
    while (f >> line) {
        int a = get(line.substr(0, line.find('-'))), b = get(line.substr(line.find('-') + 1));
        adj[a].insert(b);
        adj[b].insert(a);
    }
    int n = names.size(), count = 0;
    for (int a = 0; a < n; a++)
        for (int b : adj[a]) {
            if (b <= a) continue;
            for (int c : adj[a]) {
                if (c <= b || !adj[b].count(c)) continue;
                if (names[a][0] == 't' || names[b][0] == 't' || names[c][0] == 't') count++;
            }
        }
    printf("%d\n", count);
    S all;
    for (int i = 0; i < n; i++) all.insert(i);
    vector<int> r;
    bk(r, all, S());
    vector<string> out;
    for (int v : best) out.push_back(names[v]);
    sort(out.begin(), out.end());
    string res;
    for (size_t i = 0; i < out.size(); i++) res += (i ? "," : "") + out[i];
    printf("%s\n", res.c_str());
}
