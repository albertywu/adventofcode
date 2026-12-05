// Cellular automaton. Part 1: 10 steps. Part 2: 1e9 steps via cycle detection on grid states.
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>
using namespace std;

using Grid = vector<string>;

Grid step(const Grid& g) {
    int h = g.size(), w = g[0].size();
    Grid out = g;
    for (int r = 0; r < h; r++)
        for (int c = 0; c < w; c++) {
            int t = 0, y = 0;
            for (int dr = -1; dr <= 1; dr++)
                for (int dc = -1; dc <= 1; dc++) {
                    int rr = r + dr, cc = c + dc;
                    if ((!dr && !dc) || rr < 0 || rr >= h || cc < 0 || cc >= w) continue;
                    if (g[rr][cc] == '|') t++;
                    else if (g[rr][cc] == '#') y++;
                }
            char ch = g[r][c];
            if (ch == '.') ch = t >= 3 ? '|' : '.';
            else if (ch == '|') ch = y >= 3 ? '#' : '|';
            else ch = (y >= 1 && t >= 1) ? '#' : '.';
            out[r][c] = ch;
        }
    return out;
}

long value(const Grid& g) {
    long t = 0, y = 0;
    for (auto& row : g) for (char ch : row) { if (ch == '|') t++; else if (ch == '#') y++; }
    return t * y;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    Grid g;
    string l;
    while (getline(in, l)) if (!l.empty()) g.push_back(l);
    map<Grid, int> seen;
    vector<long> vals;
    long p1 = -1, p2;
    int i = 0, start;
    for (;;) {
        if (i == 10) p1 = value(g);
        auto it = seen.find(g);
        if (it != seen.end()) {
            start = it->second;
            p2 = vals[start + (1000000000 - start) % (i - start)];
            break;
        }
        seen[g] = i;
        vals.push_back(value(g));
        g = step(g);
        i++;
    }
    if (p1 < 0) p1 = 10 < (int)vals.size() ? vals[10] : vals[start + (10 - start) % (i - start)];
    cout << p1 << "\n" << p2 << "\n";
}
