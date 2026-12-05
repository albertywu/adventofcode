// Part 1: count distinct reduced directions from each asteroid. Part 2: from the best one, sweep
// clockwise from "up", vaporizing the nearest asteroid per direction each rotation; take the 200th.
#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <numeric>
#include <set>
#include <string>
#include <utility>
#include <vector>

using Pt = std::pair<int, int>;

Pt direction(Pt a, Pt b) {
    int dx = b.first - a.first, dy = b.second - a.second;
    int g = std::gcd(std::abs(dx), std::abs(dy));
    return {dx / g, dy / g};
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<Pt> rocks;
    std::string row;
    for (int y = 0; in >> row; y++)
        for (int x = 0; x < (int)row.size(); x++)
            if (row[x] == '#') rocks.push_back({x, y});
    Pt best = rocks[0];
    size_t bestCount = 0;
    for (Pt a : rocks) {
        std::set<Pt> seen;
        for (Pt b : rocks) if (b != a) seen.insert(direction(a, b));
        if (seen.size() > bestCount) { bestCount = seen.size(); best = a; }
    }
    std::cout << bestCount << "\n";

    std::map<Pt, std::vector<Pt>> byDir;
    for (Pt b : rocks) if (b != best) byDir[direction(best, b)].push_back(b);
    auto dist = [&](Pt b) { return std::abs(b.first - best.first) + std::abs(b.second - best.second); };
    std::vector<Pt> order;
    for (auto& [d, list] : byDir) {
        std::sort(list.begin(), list.end(), [&](Pt p, Pt q) { return dist(p) > dist(q); });  // nearest last
        order.push_back(d);
    }
    auto angle = [](Pt d) { return std::fmod(std::atan2(d.first, -d.second) + 2 * M_PI, 2 * M_PI); };
    std::sort(order.begin(), order.end(), [&](Pt p, Pt q) { return angle(p) < angle(q); });
    int count = 0;
    for (;;) {
        for (Pt d : order) {
            auto& list = byDir[d];
            if (list.empty()) continue;
            Pt hit = list.back();
            list.pop_back();
            if (++count == 200) { std::cout << hit.first * 100 + hit.second << "\n"; return 0; }
        }
    }
}
