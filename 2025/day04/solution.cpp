// Count '@' cells with <4 neighbouring '@' (p1); p2 repeatedly removes them until stable.
#include <bits/stdc++.h>
using namespace std;

vector<string> g;

vector<pair<int, int>> removable() {
    int H = g.size(), W = g[0].size();
    vector<pair<int, int>> out;
    for (int y = 0; y < H; y++)
        for (int x = 0; x < W; x++) {
            if (g[y][x] != '@') continue;
            int n = 0;
            for (int dy = -1; dy <= 1; dy++)
                for (int dx = -1; dx <= 1; dx++) {
                    int yy = y + dy, xx = x + dx;
                    if ((dy || dx) && yy >= 0 && yy < H && xx >= 0 && xx < W && g[yy][xx] == '@') n++;
                }
            if (n < 4) out.push_back({y, x});
        }
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l;
    while (in >> l) g.push_back(l);
    auto batch = removable();
    printf("%zu\n", batch.size());
    size_t total = 0;
    while (!batch.empty()) {
        total += batch.size();
        for (auto [y, x] : batch) g[y][x] = '.';
        batch = removable();
    }
    printf("%zu\n", total);
}
