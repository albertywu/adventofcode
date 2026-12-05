// BFS over states canonicalised as (elevator, sorted (generator floor, chip floor) pairs), since elements are interchangeable.
#include <bits/stdc++.h>
using namespace std;
typedef unsigned long long u64;

u64 encode(int e, vector<int> c) {
    sort(c.begin(), c.end());
    u64 k = (u64)e << 60;
    for (size_t i = 0; i < c.size(); i++) k |= (u64)c[i] << (4 * i);
    return k;
}

int solve(const vector<int>& start) {
    int n = start.size();
    u64 goal = encode(3, vector<int>(n, 15));
    u64 s = encode(0, start);
    unordered_set<u64> seen{s};
    vector<u64> level{s};
    for (int d = 0; !level.empty(); d++) {
        vector<u64> next;
        for (u64 k : level) {
            if (k == goal) return d;
            int e = k >> 60;
            vector<int> flat(2 * n);
            for (int i = 0; i < n; i++) {
                int c = (k >> (4 * i)) & 15;
                flat[2 * i] = c >> 2; flat[2 * i + 1] = c & 3;
            }
            vector<int> here;
            for (int i = 0; i < 2 * n; i++) if (flat[i] == e) here.push_back(i);
            vector<vector<int>> moves;
            for (size_t a = 0; a < here.size(); a++) {
                moves.push_back({here[a]});
                for (size_t b = a + 1; b < here.size(); b++) moves.push_back({here[a], here[b]});
            }
            for (int ne : {e - 1, e + 1}) {
                if (ne < 0 || ne > 3) continue;
                for (auto& m : moves) {
                    vector<int> nf = flat, nc(n);
                    for (int i : m) nf[i] = ne;
                    bool gens[4] = {};
                    for (int i = 0; i < n; i++) { nc[i] = nf[2 * i] * 4 + nf[2 * i + 1]; gens[nf[2 * i]] = true; }
                    bool ok = true;
                    for (int i = 0; i < n; i++) if (nf[2 * i] != nf[2 * i + 1] && gens[nf[2 * i + 1]]) ok = false;
                    if (!ok) continue;
                    u64 nk = encode(ne, nc);
                    if (seen.insert(nk).second) next.push_back(nk);
                }
            }
        }
        level = next;
    }
    return -1;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    map<string, int> gen, chip;
    vector<string> names;
    string line;
    for (int fl = 0; getline(f, line); fl++) {
        for (char& c : line) if (c == ',' || c == '.') c = ' ';
        istringstream s(line);
        vector<string> w;
        string t;
        while (s >> t) w.push_back(t);
        for (size_t i = 1; i < w.size(); i++) {
            if (w[i] == "generator") { gen[w[i - 1]] = fl; names.push_back(w[i - 1]); }
            else if (w[i] == "microchip") {
                string x = w[i - 1];
                chip[x.substr(0, x.find("-compatible"))] = fl;
            }
        }
    }
    vector<int> base;
    for (auto& e : names) base.push_back(gen[e] * 4 + chip[e]);
    printf("%d\n", solve(base));
    base.push_back(0); base.push_back(0);
    printf("%d\n", solve(base));
}
