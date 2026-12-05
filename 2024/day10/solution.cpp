// Day 10: DFS uphill from each 0; part 1 counts distinct reachable 9s, part 2 counts distinct trails (paths).
#include <bits/stdc++.h>
using namespace std;
vector<string> g;
int H, W;
void walk(int r, int c, vector<int>& ends) {
    if (g[r][c] == '9') { ends.push_back(r * W + c); return; }
    const int D[4][2] = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}};
    for (auto& d : D) {
        int y = r + d[0], x = c + d[1];
        if (y >= 0 && y < H && x >= 0 && x < W && g[y][x] == g[r][c] + 1) walk(y, x, ends);
    }
}
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string l;
    while (getline(f, l)) if (!l.empty()) g.push_back(l);
    H = g.size(); W = g[0].size();
    long long p1 = 0, p2 = 0;
    for (int r = 0; r < H; r++) for (int c = 0; c < W; c++) if (g[r][c] == '0') {
        vector<int> e;
        walk(r, c, e);
        p2 += e.size();
        p1 += set<int>(e.begin(), e.end()).size();
    }
    printf("%lld\n%lld\n", p1, p2);
}
