// Day 8: for each ordered pair of same-frequency antennas, extend the line beyond the first (one step for part 1, all steps for part 2).
#include <bits/stdc++.h>
using namespace std;
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<string> g;
    string l;
    while (getline(f, l)) if (!l.empty()) g.push_back(l);
    int H = g.size(), W = g[0].size();
    map<char, vector<pair<int, int>>> ant;
    for (int r = 0; r < H; r++) for (int c = 0; c < W; c++) if (g[r][c] != '.') ant[g[r][c]].push_back({r, c});
    set<pair<int, int>> a1, a2;
    for (auto& [ch, pts] : ant)
        for (auto [r1, c1] : pts) for (auto [r2, c2] : pts) {
            if (r1 == r2 && c1 == c2) continue;
            int dr = r1 - r2, dc = c1 - c2, r = r1, c = c1;
            for (int k = 0; r >= 0 && r < H && c >= 0 && c < W; k++, r += dr, c += dc) {
                a2.insert({r, c});
                if (k == 1) a1.insert({r, c});
            }
        }
    printf("%zu\n%zu\n", a1.size(), a2.size());
}
