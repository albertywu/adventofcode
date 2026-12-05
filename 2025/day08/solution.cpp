// Sort all pairs by distance, union-find: p1 = product of 3 largest circles after K links (K=10 for the 20-box example, else 1000);
// p2 = product of X coords of the pair whose link merges everything into one circuit.
#include <bits/stdc++.h>
using namespace std;

vector<int> par;
int find(int x) {
    while (par[x] != x) { par[x] = par[par[x]]; x = par[x]; }
    return x;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<array<long long, 3>> pts;
    long long x, y, z;
    char c;
    while (in >> x >> c >> y >> c >> z) pts.push_back({x, y, z});
    int n = pts.size(), K = n == 20 ? 10 : 1000;
    vector<tuple<long long, int, int>> pairs;
    for (int i = 0; i < n; i++)
        for (int j = i + 1; j < n; j++) {
            long long d = 0;
            for (int k = 0; k < 3; k++) d += (pts[i][k] - pts[j][k]) * (pts[i][k] - pts[j][k]);
            pairs.emplace_back(d, i, j);
        }
    sort(pairs.begin(), pairs.end());
    par.resize(n);
    iota(par.begin(), par.end(), 0);
    vector<int> sz(n, 1);
    int comps = n;
    long long p1 = -1, p2 = -1;
    for (int idx = 0; idx < (int)pairs.size(); idx++) {
        auto [d, i, j] = pairs[idx];
        int a = find(i), b = find(j);
        if (a != b) {
            if (sz[a] < sz[b]) swap(a, b);
            par[b] = a;
            sz[a] += sz[b];
            if (--comps == 1) p2 = pts[i][0] * pts[j][0];
        }
        if (idx + 1 == K) {
            vector<int> top;
            for (int r = 0; r < n; r++) if (find(r) == r) top.push_back(sz[r]);
            sort(top.rbegin(), top.rend());
            p1 = (long long)top[0] * top[1] * top[2];
        }
        if (p1 >= 0 && p2 >= 0) break;
    }
    printf("%lld\n%lld\n", p1, p2);
}
