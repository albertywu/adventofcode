// Walk the spiral square by square. Part 1: Manhattan distance of square n. Part 2: neighbour-sum values until > n.
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <set>
#include <utility>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    long n;
    f >> n;
    using P = std::pair<int, int>;
    std::set<P> seen{{0, 0}};
    std::map<P, long> vals{{{0, 0}, 1}};
    int x = 0, y = 0, dx = 1, dy = 0;
    long p1 = n == 1 ? 0 : -1, p2 = -1;
    for (long i = 2; p1 < 0 || p2 < 0; i++) {
        x += dx; y += dy;
        seen.insert({x, y});
        long v = 0;
        for (int a = -1; a <= 1; a++)
            for (int b = -1; b <= 1; b++) {
                auto it = vals.find({x + a, y + b});
                if (it != vals.end()) v += it->second;
            }
        vals[{x, y}] = v;
        if (i == n) p1 = std::abs(x) + std::abs(y);
        if (p2 < 0 && v > n) p2 = v;
        int ldx = -dy, ldy = dx;  // turn left if that square is free
        if (!seen.count({x + ldx, y + ldy})) { dx = ldx; dy = ldy; }
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
