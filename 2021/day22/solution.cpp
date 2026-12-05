// Signed cuboids: each new cuboid cancels its overlap with every existing one (inclusion-exclusion), then adds itself if "on".
#include <algorithm>
#include <array>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

typedef long long ll;
typedef array<ll, 6> Box;  // x0, x1, y0, y1, z0, z1 inclusive
struct Step { bool on; Box b; };

ll run(const vector<Step>& steps) {
    vector<pair<int, Box>> cubes;
    for (auto& s : steps) {
        vector<pair<int, Box>> added;
        for (auto& [sign, c] : cubes) {
            Box o;
            for (int i = 0; i < 6; i += 2) {
                o[i] = max(s.b[i], c[i]);
                o[i + 1] = min(s.b[i + 1], c[i + 1]);
            }
            if (o[0] <= o[1] && o[2] <= o[3] && o[4] <= o[5]) added.push_back({-sign, o});
        }
        if (s.on) added.push_back({1, s.b});
        cubes.insert(cubes.end(), added.begin(), added.end());
    }
    ll total = 0;
    for (auto& [s, c] : cubes) total += s * (c[1] - c[0] + 1) * (c[3] - c[2] + 1) * (c[5] - c[4] + 1);
    return total;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<Step> steps, init;
    while (getline(in, line)) {
        if (line.empty()) continue;
        Box b;
        char word[8];
        sscanf(line.c_str(), "%7s x=%lld..%lld,y=%lld..%lld,z=%lld..%lld", word, &b[0], &b[1], &b[2], &b[3], &b[4], &b[5]);
        bool on = string(word) == "on";
        steps.push_back({on, b});
        Box c = b;
        for (int i = 0; i < 6; i += 2) {
            c[i] = max(-50LL, c[i]);
            c[i + 1] = min(50LL, c[i + 1]);
        }
        if (c[0] <= c[1] && c[2] <= c[3] && c[4] <= c[5]) init.push_back({on, c});
    }
    cout << run(init) << "\n" << run(steps) << "\n";
}
