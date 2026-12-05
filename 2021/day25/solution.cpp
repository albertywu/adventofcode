// Simulate: all east-facing move simultaneously (with wrap), then all south-facing; stop at the first step with no move.
#include <fstream>
#include <iostream>
#include <string>
#include <utility>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> grid;
    string line;
    while (getline(in, line))
        if (!line.empty()) grid.push_back(line);
    int h = grid.size(), w = grid[0].size();
    int steps = 0;
    for (;;) {
        steps++;
        bool moved = false;
        for (int dir = 0; dir < 2; dir++) {
            char ch = dir ? 'v' : '>';
            int dy = dir, dx = 1 - dir;
            vector<pair<int, int>> movers;
            for (int y = 0; y < h; y++)
                for (int x = 0; x < w; x++)
                    if (grid[y][x] == ch && grid[(y + dy) % h][(x + dx) % w] == '.') movers.push_back({y, x});
            for (auto [y, x] : movers) {
                grid[y][x] = '.';
                grid[(y + dy) % h][(x + dx) % w] = ch;
            }
            if (!movers.empty()) moved = true;
        }
        if (!moved) break;
    }
    cout << steps << "\n*\n";
}
