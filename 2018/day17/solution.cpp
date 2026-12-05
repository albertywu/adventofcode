// Iterative water flow: a stack of falling streams; each stream falls until it lands, then
// spreads sideways, rising a row at a time while bounded by walls on both sides (settled ~).
// An unbounded row becomes flowing water (|) and spawns new streams at its open edges.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
#include <utility>
#include <vector>
using namespace std;

static bool solid(char c) { return c == '#' || c == '~'; }

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l;
    vector<pair<int, int>> cells;
    while (getline(in, l)) {
        if (l.empty()) continue;
        vector<int> n;
        for (size_t i = 0; i < l.size();) {
            if (isdigit(l[i])) {
                int v = 0;
                while (i < l.size() && isdigit(l[i])) v = v * 10 + (l[i++] - '0');
                n.push_back(v);
            } else i++;
        }
        for (int b = n[1]; b <= n[2]; b++)
            cells.push_back(l[0] == 'x' ? make_pair(n[0], b) : make_pair(b, n[0]));
    }
    int minY = 1 << 30, maxY = 0, minX = 1 << 30, maxX = 0;
    for (auto& c : cells) {
        minX = min(minX, c.first); maxX = max(maxX, c.first);
        minY = min(minY, c.second); maxY = max(maxY, c.second);
    }
    minX -= 2; maxX += 2;
    int w = maxX - minX + 1;
    vector<string> g(maxY + 2, string(w, '.'));
    for (auto& c : cells) g[c.second][c.first - minX] = '#';
    vector<pair<int, int>> stack = {{500 - minX, 0}};
    while (!stack.empty()) {
        auto [x, y] = stack.back();
        stack.pop_back();
        while (y < maxY && g[y + 1][x] == '.') { y++; g[y][x] = '|'; }
        if (y >= maxY || g[y + 1][x] == '|') continue;
        for (;;) {
            int lo = x;
            while (solid(g[y + 1][lo]) && g[y][lo - 1] != '#') lo--;
            int hi = x;
            while (solid(g[y + 1][hi]) && g[y][hi + 1] != '#') hi++;
            bool leftWall = g[y][lo - 1] == '#' && solid(g[y + 1][lo]);
            bool rightWall = g[y][hi + 1] == '#' && solid(g[y + 1][hi]);
            if (leftWall && rightWall) {
                for (int i = lo; i <= hi; i++) g[y][i] = '~';
                y--;
                g[y][x] = '|';
                continue;
            }
            for (int i = lo; i <= hi; i++) g[y][i] = '|';
            if (!leftWall && g[y + 1][lo] == '.') stack.push_back({lo, y});
            if (!rightWall && g[y + 1][hi] == '.') stack.push_back({hi, y});
            break;
        }
    }
    int flow = 0, still = 0;
    for (int y = minY; y <= maxY; y++)
        for (char ch : g[y]) {
            if (ch == '~') still++;
            if (ch == '~' || ch == '|') flow++;
        }
    cout << flow << "\n" << still << "\n";
}
