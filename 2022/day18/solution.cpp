// Day 18: part 1 counts cube faces not touching another cube; part 2 flood-fills the surrounding air and counts only
// faces touching that outside air.
#include <bits/stdc++.h>
using namespace std;
typedef array<int, 3> P;

const P DIRS[6] = {{1, 0, 0}, {-1, 0, 0}, {0, 1, 0}, {0, -1, 0}, {0, 0, 1}, {0, 0, -1}};
P add(P p, P d) { return {p[0] + d[0], p[1] + d[1], p[2] + d[2]}; }

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<P> cubes;
    set<P> s;
    int lo = 1000, hi = -1000;
    string line;
    while (getline(f, line)) {
        P p;
        if (sscanf(line.c_str(), "%d,%d,%d", &p[0], &p[1], &p[2]) != 3) continue;
        cubes.push_back(p);
        s.insert(p);
        for (int v : p) lo = min(lo, v), hi = max(hi, v);
    }
    lo--; hi++;
    int p1 = 0;
    for (auto& c : cubes) for (auto& d : DIRS) if (!s.count(add(c, d))) p1++;
    printf("%d\n", p1);
    P start = {lo, lo, lo};
    set<P> air = {start};
    vector<P> q = {start};
    for (size_t h = 0; h < q.size(); h++)
        for (auto& d : DIRS) {
            P n = add(q[h], d);
            bool in = true;
            for (int v : n) if (v < lo || v > hi) in = false;
            if (in && !s.count(n) && air.insert(n).second) q.push_back(n);
        }
    int p2 = 0;
    for (auto& c : cubes) for (auto& d : DIRS) if (air.count(add(c, d))) p2++;
    printf("%d\n", p2);
}
