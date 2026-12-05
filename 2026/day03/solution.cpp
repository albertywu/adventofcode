// Day 3: count squares (axis-aligned; then any rotation) whose four corners are all trees.
// Every square has one edge vector (a, b), a > 0, b >= 0; corners p, p+(a,b), p+(a-b,a+b), p+(-b,a).
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

static vector<string> grid;
static int H, W;

static bool at(int x, int y) { return x >= 0 && x < W && grid[y][x] == '#'; }

static long long count(bool axisOnly) {
    long long n = 0;
    for (int a = 1; a < H; a++)
        for (int b = 0; b < (axisOnly ? 1 : H - a); b++)
            for (int y = 0; y < H - a - b; y++)
                for (int x = 0; x < W; x++)
                    if (at(x, y) && at(x + a, y + b) && at(x + a - b, y + a + b) && at(x - b, y + a)) n++;
    return n;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line))
        if (!line.empty()) grid.push_back(line);
    H = grid.size();
    W = grid[0].size();
    cout << count(true) << "\n";
    cout << count(false) << "\n";
}
