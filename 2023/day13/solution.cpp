// Day 13: mirror lines. Count mismatching cells across each candidate line; part 1 wants 0, part 2 exactly 1.
#include <bits/stdc++.h>
using namespace std;

int summarize(const vector<string>& g, int want) {
    int h = g.size(), w = g[0].size();
    for (int r = 1; r < h; r++) {
        int bad = 0;
        for (int k = 0; k < min(r, h - r); k++)
            for (int c = 0; c < w; c++) bad += g[r-1-k][c] != g[r+k][c];
        if (bad == want) return 100 * r;
    }
    for (int c = 1; c < w; c++) {
        int bad = 0;
        for (int k = 0; k < min(c, w - c); k++)
            for (int y = 0; y < h; y++) bad += g[y][c-1-k] != g[y][c+k];
        if (bad == want) return c;
    }
    return 0;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<string> g;
    long p1 = 0, p2 = 0;
    auto flush = [&]() { if (!g.empty()) { p1 += summarize(g, 0); p2 += summarize(g, 1); g.clear(); } };
    while (getline(in, line)) { if (line.empty()) flush(); else g.push_back(line); }
    flush();
    printf("%ld\n%ld\n", p1, p2);
}
