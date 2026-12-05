// Day 3: scan numbers; a number is a part if any neighbour is a symbol. '*' touching exactly two numbers is a gear.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> g;
    string l;
    while (in >> l) g.push_back(l);
    int H = g.size(), W = g[0].size();
    long p1 = 0;
    map<int, vector<long>> gears;
    for (int r = 0; r < H; r++) {
        int c = 0;
        while (c < W) {
            if (!isdigit(g[r][c])) { c++; continue; }
            int e = c;
            while (e < W && isdigit(g[r][e])) e++;
            long n = stol(g[r].substr(c, e - c));
            bool part = false;
            for (int rr = max(0, r - 1); rr < min(H, r + 2); rr++)
                for (int cc = max(0, c - 1); cc < min(W, e + 1); cc++) {
                    char ch = g[rr][cc];
                    if (!isdigit(ch) && ch != '.') {
                        part = true;
                        if (ch == '*') gears[rr * W + cc].push_back(n);
                    }
                }
            if (part) p1 += n;
            c = e;
        }
    }
    long p2 = 0;
    for (auto& [k, v] : gears) if (v.size() == 2) p2 += v[0] * v[1];
    printf("%ld\n%ld\n", p1, p2);
}
