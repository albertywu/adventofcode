// Enhance on a grid that grows by 1 each step; the infinite background is tracked (it flips if rule[0] is '#').
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line, head;
    while (getline(in, line) && !line.empty()) head += line;
    vector<int> rule;
    for (char c : head) rule.push_back(c == '#');
    vector<vector<int>> grid;
    while (getline(in, line)) {
        if (line.empty()) continue;
        vector<int> row;
        for (char c : line) row.push_back(c == '#');
        grid.push_back(row);
    }
    int bg = 0;
    for (int i = 1; i <= 50; i++) {
        int h = grid.size(), w = grid[0].size();
        auto at = [&](int y, int x) { return (y >= 0 && y < h && x >= 0 && x < w) ? grid[y][x] : bg; };
        vector<vector<int>> out(h + 2, vector<int>(w + 2));
        for (int y = -1; y <= h; y++)
            for (int x = -1; x <= w; x++) {
                int idx = 0;
                for (int dy = -1; dy <= 1; dy++)
                    for (int dx = -1; dx <= 1; dx++) idx = idx * 2 + at(y + dy, x + dx);
                out[y + 1][x + 1] = rule[idx];
            }
        grid = out;
        bg = rule[bg ? 511 : 0];
        if (i == 2 || i == 50) {
            int sum = 0;
            for (auto& r : grid)
                for (int v : r) sum += v;
            cout << sum << "\n";
        }
    }
}
