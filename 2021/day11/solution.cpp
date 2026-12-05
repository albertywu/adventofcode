// Simulate steps: +1 everywhere, cascade flashes (each flash adds 1 to its 8 neighbours), reset flashed cells to 0.
// Part 1: flashes in the first 100 steps. Part 2: first step on which all cells flash.
#include <fstream>
#include <iostream>
#include <string>
#include <utility>
#include <vector>
using namespace std;

vector<vector<int>> g;
int H, W;

int step() {
    vector<pair<int, int>> stack;
    for (int r = 0; r < H; r++)
        for (int c = 0; c < W; c++)
            if (++g[r][c] == 10) stack.push_back({r, c});
    int flashed = 0;
    while (!stack.empty()) {
        auto [r, c] = stack.back();
        stack.pop_back();
        flashed++;
        for (int dr = -1; dr <= 1; dr++)
            for (int dc = -1; dc <= 1; dc++) {
                int a = r + dr, b = c + dc;
                if ((dr || dc) && a >= 0 && a < H && b >= 0 && b < W && ++g[a][b] == 10) stack.push_back({a, b});
            }
    }
    for (auto& row : g)
        for (int& v : row)
            if (v > 9) v = 0;
    return flashed;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string l;
    while (f >> l) {
        vector<int> row;
        for (char ch : l) row.push_back(ch - '0');
        g.push_back(row);
    }
    H = g.size();
    W = g[0].size();
    int total = 0, n = 0, firstAll = 0;
    while (firstAll == 0 || n < 100) {
        n++;
        int fl = step();
        if (n <= 100) total += fl;
        if (fl == H * W && firstAll == 0) firstAll = n;
    }
    cout << total << "\n" << firstAll << "\n";
}
