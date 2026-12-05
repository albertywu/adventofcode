// Simulate the 50x6 screen (rect / rotate row / rotate column); part 2 reads the lit pixels with a 5x6-cell OCR.
#include <bits/stdc++.h>
using namespace std;

const int W = 50, H = 6;

// 6 rows per glyph, '/'-separated; narrower rows are padded to the 5-column cell.
const vector<pair<char, string>> FONT = {
    {'A', ".##./#..#/#..#/####/#..#/#..#"}, {'B', "###./#..#/###./#..#/#..#/###."}, {'C', ".##./#..#/#.../#.../#..#/.##."},
    {'E', "####/#.../###./#.../#.../####"}, {'F', "####/#.../###./#.../#.../#..."}, {'G', ".##./#..#/#.../#.##/#..#/.###"},
    {'H', "#..#/#..#/####/#..#/#..#/#..#"}, {'I', ".###/..#./..#./..#./..#./.###"}, {'J', "..##/...#/...#/...#/#..#/.##."},
    {'K', "#..#/#.#./##../#.#./#.#./#..#"}, {'L', "#.../#.../#.../#.../#.../####"}, {'O', ".##./#..#/#..#/#..#/#..#/.##."},
    {'P', "###./#..#/#..#/###./#.../#..."}, {'R', "###./#..#/#..#/###./#.#./#..#"}, {'S', ".###/#.../#.../.##./...#/###."},
    {'U', "#..#/#..#/#..#/#..#/#..#/.##."}, {'Y', "#...#/#...#/.#.#./..#../..#../..#.."},
    {'Z', "####/...#/..#./.#../#.../####"},
};

int main(int argc, char** argv) {
    map<string, char> glyphs;
    for (auto& [k, v] : FONT) {
        string cell, row;
        stringstream ss(v);
        while (getline(ss, row, '/')) cell += row + string(5 - row.size(), '.');
        glyphs[cell] = k;
    }
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    int g[H][W] = {};
    string l;
    while (getline(in, l)) {
        if (l.empty()) continue;
        if (l.rfind("rect", 0) == 0) {
            int a, b;
            sscanf(l.c_str(), "rect %dx%d", &a, &b);
            for (int y = 0; y < b; y++) for (int x = 0; x < a; x++) g[y][x] = 1;
        } else if (l.find("row") != string::npos) {
            int y, n;
            sscanf(l.c_str(), "rotate row y=%d by %d", &y, &n);
            int row[W];
            memcpy(row, g[y], sizeof row);
            for (int x = 0; x < W; x++) g[y][(x + n) % W] = row[x];
        } else {
            int x, n;
            sscanf(l.c_str(), "rotate column x=%d by %d", &x, &n);
            int col[H];
            for (int y = 0; y < H; y++) col[y] = g[y][x];
            for (int y = 0; y < H; y++) g[(y + n) % H][x] = col[y];
        }
    }
    int lit = 0;
    for (auto& r : g) for (int v : r) lit += v;
    printf("%d\n", lit);
    string out;
    for (int c = 0; c < W; c += 5) {
        string cell;
        for (int y = 0; y < H; y++) for (int x = c; x < c + 5; x++) cell += g[y][x] ? '#' : '.';
        out += glyphs.count(cell) ? glyphs[cell] : '?';
    }
    printf("%s\n", out.c_str());
}
