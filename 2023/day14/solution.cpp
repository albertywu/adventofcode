// Day 14: roll rocks north and sum load; part 2 runs 1e9 spin cycles using cycle detection on the grid state.
#include <bits/stdc++.h>
using namespace std;
typedef vector<string> Grid;

Grid tiltNorth(Grid g) {
    int h = g.size(), w = g[0].size();
    for (int c = 0; c < w; c++) {
        int fr = 0;
        for (int r = 0; r < h; r++) {
            if (g[r][c] == '#') fr = r + 1;
            else if (g[r][c] == 'O') { g[r][c] = '.'; g[fr][c] = 'O'; fr++; }
        }
    }
    return g;
}

Grid rotateCw(const Grid& g) {
    int h = g.size(), w = g[0].size();
    Grid out(w, string(h, ' '));
    for (int c = 0; c < w; c++)
        for (int r = 0; r < h; r++) out[c][r] = g[h - 1 - r][c];
    return out;
}

Grid spin(Grid g) {
    for (int i = 0; i < 4; i++) g = rotateCw(tiltNorth(g));
    return g;
}

long load(const Grid& g) {
    long s = 0;
    for (size_t i = 0; i < g.size(); i++) s += count(g[i].begin(), g[i].end(), 'O') * (long)(g.size() - i);
    return s;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    Grid grid;
    string line;
    while (getline(in, line)) if (!line.empty()) grid.push_back(line);
    printf("%ld\n", load(tiltNorth(grid)));
    const long total = 1000000000;
    map<Grid, long> seen;
    Grid g = grid;
    for (long i = 0; i < total;) {
        auto it = seen.find(g);
        if (it != seen.end()) {
            long l = i - it->second;
            i += (total - i) / l * l;
            seen.clear();
            if (i >= total) break;
        }
        seen[g] = i;
        g = spin(g);
        i++;
    }
    printf("%ld\n", load(g));
}
