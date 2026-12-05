// Day 12: ferry navigation. Part 1 moves/turns the ship; part 2 moves a waypoint that the ship follows on F.
#include <bits/stdc++.h>
using namespace std;

// Rotate (x, y) counter-clockwise by deg (a multiple of 90).
void rotate(int& x, int& y, int deg) {
    for (int i = 0; i < ((deg / 90) % 4 + 4) % 4; i++) { int t = x; x = -y; y = t; }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<pair<char, int>> cmds;
    string s;
    while (in >> s) cmds.push_back({s[0], stoi(s.substr(1))});
    map<char, pair<int, int>> dir = {{'N', {0, 1}}, {'S', {0, -1}}, {'E', {1, 0}}, {'W', {-1, 0}}};
    for (int part = 1; part <= 2; part++) {
        int x = 0, y = 0, hx = part == 1 ? 1 : 10, hy = part == 1 ? 0 : 1;
        for (auto [c, n] : cmds) {
            if (dir.count(c)) {
                (part == 1 ? x : hx) += dir[c].first * n;
                (part == 1 ? y : hy) += dir[c].second * n;
            } else if (c == 'L') rotate(hx, hy, n);
            else if (c == 'R') rotate(hx, hy, -n);
            else { x += hx * n; y += hy * n; }
        }
        printf("%d\n", abs(x) + abs(y));
    }
}
