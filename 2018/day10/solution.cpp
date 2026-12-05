// Step time until the points' bounding box height is minimal (message converged), then OCR the 6x10 glyphs.
#include <algorithm>
#include <climits>
#include <fstream>
#include <iostream>
#include <map>
#include <set>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

static const map<string, char> GLYPHS = {
    {"..##../.#..#./#....#/#....#/#....#/######/#....#/#....#/#....#/#....#", 'A'},
    {"#####./#....#/#....#/#....#/#####./#....#/#....#/#....#/#....#/#####.", 'B'},
    {".####./#....#/#...../#...../#...../#...../#...../#...../#....#/.####.", 'C'},
    {"######/#...../#...../#...../#####./#...../#...../#...../#...../######", 'E'},
    {"######/#...../#...../#...../#####./#...../#...../#...../#...../#.....", 'F'},
    {".####./#....#/#...../#...../#...../#..###/#....#/#....#/#...##/.###.#", 'G'},
    {"#....#/#....#/#....#/#....#/######/#....#/#....#/#....#/#....#/#....#", 'H'},
    {"...###/....#./....#./....#./....#./....#./....#./#...#./#...#./.###..", 'J'},
    {"#....#/#...#./#..#../#.#.../##..../##..../#.#.../#..#../#...#./#....#", 'K'},
    {"#...../#...../#...../#...../#...../#...../#...../#...../#...../######", 'L'},
    {"#....#/##...#/##...#/#.#..#/#.#..#/#..#.#/#..#.#/#...##/#...##/#....#", 'N'},
    {"#####./#....#/#....#/#....#/#####./#...../#...../#...../#...../#.....", 'P'},
    {"#####./#....#/#....#/#....#/#####./#..#../#...#./#...#./#....#/#....#", 'R'},
    {"#....#/#....#/.#..#./.#..#./..##../..##../.#..#./.#..#./#....#/#....#", 'X'},
    {"######/.....#/.....#/....#./...#../..#.../.#..../#...../#...../######", 'Z'},
};

struct P { long long x, y, vx, vy; };
vector<P> pts;

long long height(long long t) {
    long long lo = LLONG_MAX, hi = LLONG_MIN;
    for (auto& p : pts) { long long y = p.y + p.vy * t; lo = min(lo, y); hi = max(hi, y); }
    return hi - lo;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) {
        for (char& c : line) if (!isdigit((unsigned char)c) && c != '-') c = ' ';
        istringstream ss(line);
        P p;
        if (ss >> p.x >> p.y >> p.vx >> p.vy) pts.push_back(p);
    }
    long long t = 0;
    while (height(t + 1) < height(t)) t++;
    set<pair<long long, long long>> cells;
    long long minx = LLONG_MAX, maxx = LLONG_MIN, miny = LLONG_MAX;
    for (auto& p : pts) {
        long long x = p.x + p.vx * t, y = p.y + p.vy * t;
        cells.insert({x, y});
        minx = min(minx, x); maxx = max(maxx, x); miny = min(miny, y);
    }
    long long width = maxx - minx + 1;
    string text;
    for (long long i = 0; i < (width + 2) / 8; i++) {
        string key;
        for (int r = 0; r < 10; r++) {
            if (r) key += '/';
            for (int c = 0; c < 6; c++) key += cells.count({minx + 8 * i + c, miny + r}) ? '#' : '.';
        }
        auto it = GLYPHS.find(key);
        text += it == GLYPHS.end() ? '?' : it->second;
    }
    cout << text << "\n" << t << "\n";
}
