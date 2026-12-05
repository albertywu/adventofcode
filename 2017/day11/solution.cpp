// Hex grid with axial coords; distance = (|q|+|r|+|q+r|)/2. p1 = final distance, p2 = max distance along the path.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    map<string, pair<int, int>> d = {{"n", {0, -1}}, {"s", {0, 1}}, {"ne", {1, -1}}, {"sw", {-1, 1}}, {"nw", {-1, 0}}, {"se", {1, 0}}};
    int q = 0, r = 0, best = 0;
    auto dist = [&] { return (abs(q) + abs(r) + abs(q + r)) / 2; };
    string tok;
    while (getline(f, tok, ',')) {
        string t;
        for (char c : tok) if (!isspace((unsigned char)c)) t += c;
        if (t.empty()) continue;
        q += d[t].first;
        r += d[t].second;
        best = max(best, dist());
    }
    printf("%d\n%d\n", dist(), best);
}
