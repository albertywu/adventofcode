// Day 6: simulate the guard (turn right at '#'). Part 2: try an obstacle on each visited cell, detect loops by repeated (pos, dir).
#include <bits/stdc++.h>
using namespace std;
int H, W, sr, sc;
vector<char> wall;
const int DR[4] = {-1, 0, 1, 0}, DC[4] = {0, 1, 0, -1};
// fills cells with visited positions; returns false on a loop
bool walk(int extra, vector<int>& cells) {
    vector<char> seen(H * W * 4, 0);
    cells.clear();
    int r = sr, c = sc, d = 0;
    for (;;) {
        int k = (r * W + c) * 4 + d, b = k - d;
        if (seen[k]) return false;
        if (!(seen[b] || seen[b + 1] || seen[b + 2] || seen[b + 3])) cells.push_back(r * W + c);
        seen[k] = 1;
        int nr = r + DR[d], nc = c + DC[d];
        if (nr < 0 || nr >= H || nc < 0 || nc >= W) return true;
        if (wall[nr * W + nc] || nr * W + nc == extra) d = (d + 1) % 4;
        else { r = nr; c = nc; }
    }
}
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<string> g;
    string l;
    while (getline(f, l)) if (!l.empty()) g.push_back(l);
    H = g.size(); W = g[0].size();
    wall.assign(H * W, 0);
    for (int r = 0; r < H; r++) for (int c = 0; c < W; c++) {
        wall[r * W + c] = g[r][c] == '#';
        if (g[r][c] == '^') { sr = r; sc = c; }
    }
    vector<int> path, tmp;
    walk(-1, path);
    printf("%zu\n", path.size());
    int p2 = 0;
    for (int q : path) if (q != sr * W + sc && !walk(q, tmp)) p2++;
    printf("%d\n", p2);
}
