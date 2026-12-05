// Simulate a rope of N knots; each knot follows the one before it by sign-clamped steps. Count distinct tail cells (N=2, N=10).
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <set>
#include <string>
#include <utility>
#include <vector>

int sign(int x) { return (x > 0) - (x < 0); }

size_t simulate(const std::vector<std::pair<char, int>>& moves, int n) {
    std::vector<std::pair<int, int>> knots(n, {0, 0});
    std::set<std::pair<int, int>> seen = {{0, 0}};
    for (auto [d, k] : moves) {
        int dx = d == 'R' ? 1 : d == 'L' ? -1 : 0;
        int dy = d == 'U' ? 1 : d == 'D' ? -1 : 0;
        for (int s = 0; s < k; s++) {
            knots[0].first += dx;
            knots[0].second += dy;
            for (int i = 1; i < n; i++) {
                int ddx = knots[i - 1].first - knots[i].first;
                int ddy = knots[i - 1].second - knots[i].second;
                if (abs(ddx) > 1 || abs(ddy) > 1) {
                    knots[i].first += sign(ddx);
                    knots[i].second += sign(ddy);
                }
            }
            seen.insert(knots[n - 1]);
        }
    }
    return seen.size();
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::pair<char, int>> moves;
    std::string line;
    while (std::getline(in, line)) {
        if (line.size() < 3) continue;
        moves.push_back({line[0], std::stoi(line.substr(2))});
    }
    std::cout << simulate(moves, 2) << "\n" << simulate(moves, 10) << "\n";
}
