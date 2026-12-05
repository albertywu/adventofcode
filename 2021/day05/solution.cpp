// Rasterize each segment onto a grid of counters; count cells covered >= 2 times (axis-aligned only, then with diagonals).
#include <algorithm>
#include <array>
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>
using namespace std;

int sgn(int x) { return (x > 0) - (x < 0); }

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<array<int, 4>> segs;
    string line;
    while (getline(f, line)) {
        array<int, 4> s;
        if (sscanf(line.c_str(), "%d,%d -> %d,%d", &s[0], &s[1], &s[2], &s[3]) == 4) segs.push_back(s);
    }
    auto overlaps = [&](bool diagonals) {
        map<pair<int, int>, int> g;
        for (auto& s : segs) {
            int dx = sgn(s[2] - s[0]), dy = sgn(s[3] - s[1]);
            if (dx && dy && !diagonals) continue;
            int n = max(abs(s[2] - s[0]), abs(s[3] - s[1]));
            for (int i = 0; i <= n; i++) g[{s[0] + i * dx, s[1] + i * dy}]++;
        }
        int c = 0;
        for (auto& [k, v] : g) c += v >= 2;
        return c;
    };
    cout << overlaps(false) << "\n" << overlaps(true) << "\n";
}
