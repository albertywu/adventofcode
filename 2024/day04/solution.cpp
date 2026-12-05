// Day 4: count XMAS in 8 directions; part 2 counts X-shaped MAS (both diagonals are MAS/SAM around an A).
#include <bits/stdc++.h>
using namespace std;
static bool ms(char a, char b) { return (a == 'M' && b == 'S') || (a == 'S' && b == 'M'); }
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<string> g;
    string l;
    while (getline(f, l)) if (!l.empty()) g.push_back(l);
    int H = g.size(), W = g[0].size(), p1 = 0, p2 = 0;
    const char* X = "XMAS";
    for (int r = 0; r < H; r++) for (int c = 0; c < W; c++) {
        for (int dr = -1; dr <= 1; dr++) for (int dc = -1; dc <= 1; dc++) {
            if (!dr && !dc) continue;
            bool ok = true;
            for (int k = 0; k < 4 && ok; k++) {
                int y = r + dr * k, x = c + dc * k;
                ok = y >= 0 && y < H && x >= 0 && x < W && g[y][x] == X[k];
            }
            if (ok) p1++;
        }
        if (g[r][c] == 'A' && r > 0 && r < H - 1 && c > 0 && c < W - 1 &&
            ms(g[r - 1][c - 1], g[r + 1][c + 1]) && ms(g[r - 1][c + 1], g[r + 1][c - 1])) p2++;
    }
    printf("%d\n%d\n", p1, p2);
}
