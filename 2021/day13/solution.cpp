// Fold the dot set (reflect coordinates past each fold line); part 1 = dots after first fold,
// part 2 = OCR the final 4x6 letter art.
#include <cstdio>
#include <fstream>
#include <iostream>
#include <set>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

static const string LETTERS = "ABCEFGHIJKLOPRSUZ";
static const vector<string> GLYPHS = {
    ".##.#..##..######..##..#",
    "###.#..####.#..##..####.",
    ".##.#..##...#...#..#.##.",
    "#####...###.#...#...####",
    "#####...###.#...#...#...",
    ".##.#..##...#.###..#.###",
    "#..##..######..##..##..#",
    ".###..#...#...#...#..###",
    "..##...#...#...##..#.##.",
    "#..##.#.##..#.#.#.#.#..#",
    "#...#...#...#...#...####",
    ".##.#..##..##..##..#.##.",
    "###.#..##..####.#...#...",
    "###.#..##..####.#.#.#..#",
    ".####...#....##....####.",
    "#..##..##..##..##..#.##.",
    "####...#..#..#..#...####",
};

string ocr(const set<pair<int, int>>& dots, int width) {
    string out;
    for (int i = 0; i < (width + 1) / 5; i++) {
        string key;
        for (int y = 0; y < 6; y++)
            for (int x = 0; x < 4; x++) key += dots.count({5 * i + x, y}) ? '#' : '.';
        char c = '?';
        for (size_t g = 0; g < GLYPHS.size(); g++)
            if (GLYPHS[g] == key) c = LETTERS[g];
        out += c;
    }
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    set<pair<int, int>> dots;
    while (getline(in, line) && !line.empty()) {
        int x, y;
        sscanf(line.c_str(), "%d,%d", &x, &y);
        dots.insert({x, y});
    }
    size_t part1 = 0;
    int width = 0, n = 0;
    while (getline(in, line)) {
        if (line.empty()) continue;
        int v = stoi(line.substr(line.find('=') + 1));
        bool axisX = line.find("x=") != string::npos;
        set<pair<int, int>> next;
        for (auto [x, y] : dots) {
            if (axisX && x > v) x = 2 * v - x;
            if (!axisX && y > v) y = 2 * v - y;
            next.insert({x, y});
        }
        if (axisX) width = v;
        dots = next;
        if (n++ == 0) part1 = dots.size();
    }
    cout << part1 << "\n" << ocr(dots, width) << "\n";
}
