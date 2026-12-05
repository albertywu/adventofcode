// Day 16: trace light through mirrors/splitters with an explicit stack over (row, col, dir) states; part 2 tries every edge entry.
#include <bits/stdc++.h>
using namespace std;

vector<string> grid;
int H, W;
const int DR[4] = {-1, 0, 1, 0}, DC[4] = {0, 1, 0, -1};  // up right down left
const int SLASH[4] = {1, 0, 3, 2}, BACK[4] = {3, 2, 1, 0};

int energized(int r0, int c0, int d0) {
    vector<char> seen(H * W * 4, 0), cells(H * W, 0);
    int count = 0;
    vector<array<int, 3>> st = {{r0, c0, d0}};
    while (!st.empty()) {
        auto [r, c, d] = st.back();
        st.pop_back();
        if (r < 0 || r >= H || c < 0 || c >= W) continue;
        int k = (r * W + c) * 4 + d;
        if (seen[k]) continue;
        seen[k] = 1;
        if (!cells[r * W + c]) { cells[r * W + c] = 1; count++; }
        char ch = grid[r][c];
        vector<int> dirs;
        if (ch == '/') dirs = {SLASH[d]};
        else if (ch == '\\') dirs = {BACK[d]};
        else if (ch == '|' && d % 2 == 1) dirs = {0, 2};
        else if (ch == '-' && d % 2 == 0) dirs = {1, 3};
        else dirs = {d};
        for (int nd : dirs) st.push_back({r + DR[nd], c + DC[nd], nd});
    }
    return count;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) if (!line.empty()) grid.push_back(line);
    H = grid.size(); W = grid[0].size();
    printf("%d\n", energized(0, 0, 1));
    int best = 0;
    for (int i = 0; i < H; i++) best = max({best, energized(i, 0, 1), energized(i, W - 1, 3)});
    for (int j = 0; j < W; j++) best = max({best, energized(0, j, 2), energized(H - 1, j, 0)});
    printf("%d\n", best);
}
