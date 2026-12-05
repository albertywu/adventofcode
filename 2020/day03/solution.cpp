// Day 3: count trees hit on a horizontally repeating grid for each slope (right, down).
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> g;
    string line;
    while (in >> line) g.push_back(line);
    auto trees = [&](int dx, int dy) {
        long long n = 0;
        for (int y = 0; y < (int)g.size(); y += dy)
            if (g[y][(y / dy * dx) % g[0].size()] == '#') n++;
        return n;
    };
    printf("%lld\n", trees(3, 1));
    long long p = 1;
    for (auto [dx, dy] : vector<pair<int, int>>{{1, 1}, {3, 1}, {5, 1}, {7, 1}, {1, 2}}) p *= trees(dx, dy);
    printf("%lld\n", p);
}
