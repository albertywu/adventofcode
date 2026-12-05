// Day 22: drop bricks in z order onto a height map, record who supports whom. Part 1: bricks nobody depends on solely; part 2: chain-reaction size per brick.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<array<int, 6>> bricks;  // z1 z2 xa xb ya yb
    int x1, y1, z1, x2, y2, z2;
    char c;
    while (in >> x1 >> c >> y1 >> c >> z1 >> c >> x2 >> c >> y2 >> c >> z2)
        bricks.push_back({min(z1, z2), max(z1, z2), min(x1, x2), max(x1, x2), min(y1, y2), max(y1, y2)});
    sort(bricks.begin(), bricks.end());
    int n = bricks.size();
    map<pair<int, int>, pair<int, int>> top;  // (x, y) -> (height, brick)
    vector<set<int>> below(n), above(n);
    for (int i = 0; i < n; i++) {
        auto& b = bricks[i];
        int rest = 0;
        for (int x = b[2]; x <= b[3]; x++)
            for (int y = b[4]; y <= b[5]; y++) {
                auto it = top.find({x, y});
                if (it != top.end()) rest = max(rest, it->second.first);
            }
        for (int x = b[2]; x <= b[3]; x++)
            for (int y = b[4]; y <= b[5]; y++) {
                auto it = top.find({x, y});
                if (it != top.end() && it->second.first == rest) {
                    below[i].insert(it->second.second);
                    above[it->second.second].insert(i);
                }
                top[{x, y}] = {rest + b[1] - b[0] + 1, i};
            }
    }
    int p1 = 0;
    for (int i = 0; i < n; i++) {
        bool ok = true;
        for (int j : above[i]) if (below[j].size() <= 1) ok = false;
        p1 += ok;
    }
    printf("%d\n", p1);
    long total = 0;
    for (int i = 0; i < n; i++) {
        set<int> fallen = {i};
        vector<int> queue = {i};
        while (!queue.empty()) {
            int cur = queue.back();
            queue.pop_back();
            for (int j : above[cur]) {
                if (fallen.count(j)) continue;
                bool all = true;
                for (int b : below[j]) if (!fallen.count(b)) all = false;
                if (all) { fallen.insert(j); queue.push_back(j); }
            }
        }
        total += fallen.size() - 1;
    }
    printf("%ld\n", total);
}
