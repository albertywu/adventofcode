// Game of life on the grid for 100 steps; part 2 forces the four corners to stay on.
#include <bits/stdc++.h>
using namespace std;
typedef vector<vector<int>> Grid;

static int run(const Grid& init, bool stuck) {
    int H = init.size(), W = init[0].size();
    Grid g = init;
    auto pin = [&]() {
        if (stuck) g[0][0] = g[0][W - 1] = g[H - 1][0] = g[H - 1][W - 1] = 1;
    };
    pin();
    for (int s = 0; s < 100; s++) {
        Grid n(H, vector<int>(W, 0));
        for (int y = 0; y < H; y++)
            for (int x = 0; x < W; x++) {
                int c = 0;
                for (int j = max(0, y - 1); j < min(H, y + 2); j++)
                    for (int i = max(0, x - 1); i < min(W, x + 2); i++) c += g[j][i];
                c -= g[y][x];
                n[y][x] = c == 3 || (g[y][x] && c == 2);
            }
        g = n;
        pin();
    }
    int total = 0;
    for (auto& r : g) for (int v : r) total += v;
    return total;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    Grid init;
    string line;
    while (getline(in, line)) {
        if (line.empty()) continue;
        vector<int> r;
        for (char c : line) if (c == '#' || c == '.') r.push_back(c == '#');
        init.push_back(r);
    }
    cout << run(init, false) << "\n" << run(init, true) << "\n";
}
