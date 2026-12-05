// Record first-visit step counts of wire 1 in a map, walk wire 2 and look up crossings.
#include <algorithm>
#include <cstdlib>
#include <fstream>
#include <functional>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <utility>

using Pt = std::pair<int, int>;

void walk(const std::string& path, const std::function<void(Pt, int)>& visit) {
    int x = 0, y = 0, s = 0;
    std::stringstream ss(path);
    std::string tok;
    while (std::getline(ss, tok, ',')) {
        int dx = 0, dy = 0;
        switch (tok[0]) {
            case 'R': dx = 1; break;
            case 'L': dx = -1; break;
            case 'U': dy = 1; break;
            default: dy = -1;
        }
        int n = std::stoi(tok.substr(1));
        for (int i = 0; i < n; i++) { x += dx; y += dy; visit({x, y}, ++s); }
    }
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::string l1, l2;
    in >> l1 >> l2;
    std::map<Pt, int> first;
    walk(l1, [&](Pt p, int s) { first.emplace(p, s); });
    int best1 = 1 << 30, best2 = 1 << 30;
    walk(l2, [&](Pt p, int s) {
        auto it = first.find(p);
        if (it != first.end()) {
            best1 = std::min(best1, std::abs(p.first) + std::abs(p.second));
            best2 = std::min(best2, it->second + s);
        }
    });
    std::cout << best1 << "\n" << best2 << "\n";
}
