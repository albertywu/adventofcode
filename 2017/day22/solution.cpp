// Langton-style walk over a sparse map of node states; part 1 has 2 states (10k bursts), part 2 has 4 (10M bursts).
#include <fstream>
#include <iostream>
#include <string>
#include <unordered_map>
#include <vector>
using namespace std;

using Grid = unordered_map<long long, int>;
static long long key(long long x, long long y) { return (y + (1 << 20)) * (1LL << 22) + (x + (1 << 20)); }

static long long run(const Grid &start, long long cx, long long cy, long long bursts, bool part2) {
    Grid grid = start;
    long long x = cx, y = cy, dx = 0, dy = -1, infected = 0;
    for (long long i = 0; i < bursts; i++) {
        int &s = grid[key(x, y)];
        if (s == 0) { long long t = dx; dx = dy; dy = -t; }
        else if (s == 2) { long long t = dx; dx = -dy; dy = t; }
        else if (s == 3) { dx = -dx; dy = -dy; }
        s = part2 ? (s + 1) % 4 : (s == 0 ? 2 : 0);
        if (s == 2) infected++;
        x += dx; y += dy;
    }
    return infected;
}

int main(int argc, char **argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> rows;
    string l;
    while (getline(in, l)) {
        while (!l.empty() && isspace((unsigned char)l.back())) l.pop_back();
        if (!l.empty()) rows.push_back(l);
    }
    // states: 0 clean, 1 weakened, 2 infected, 3 flagged
    Grid start;
    for (size_t y = 0; y < rows.size(); y++)
        for (size_t x = 0; x < rows[y].size(); x++)
            if (rows[y][x] == '#') start[key(x, y)] = 2;
    long long cx = rows[0].size() / 2, cy = rows.size() / 2;
    cout << run(start, cx, cy, 10000, false) << "\n";
    cout << run(start, cx, cy, 10000000, true) << "\n";
}
