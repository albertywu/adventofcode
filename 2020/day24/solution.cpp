// Hex grid in axial coordinates: flip tiles per path, then 100 rounds of the black-tile automaton.
#include <bits/stdc++.h>
using namespace std;
typedef pair<int, int> P;
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    map<string, P> D = {{"e", {1, 0}}, {"w", {-1, 0}}, {"ne", {1, -1}}, {"nw", {0, -1}}, {"se", {0, 1}}, {"sw", {-1, 1}}};
    set<P> black;
    string line;
    while (in >> line) {
        P p = {0, 0};
        for (size_t i = 0; i < line.size();) {
            size_t n = (line[i] == 'n' || line[i] == 's') ? 2 : 1;
            P d = D[line.substr(i, n)];
            p.first += d.first;
            p.second += d.second;
            i += n;
        }
        if (!black.erase(p)) black.insert(p);
    }
    printf("%zu\n", black.size());
    for (int day = 0; day < 100; day++) {
        map<P, int> cnt;
        for (auto [q, r] : black)
            for (auto& [k, d] : D) cnt[{q + d.first, r + d.second}]++;
        set<P> next;
        for (auto& [p, n] : cnt)
            if (n == 2 || (n == 1 && black.count(p))) next.insert(p);
        black = next;
    }
    printf("%zu\n", black.size());
}
