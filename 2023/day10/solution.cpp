// Day 10: trace the loop from S; part 1 = loop length / 2; part 2 = shoelace area then Pick's theorem for interior tiles.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

pair<int, int> delta(char d) {
    switch (d) { case 'N': return {-1, 0}; case 'S': return {1, 0}; case 'E': return {0, 1}; default: return {0, -1}; }
}
char opp(char d) {
    switch (d) { case 'N': return 'S'; case 'S': return 'N'; case 'E': return 'W'; default: return 'E'; }
}
string pipe(char ch) {
    switch (ch) {
        case '|': return "NS"; case '-': return "EW"; case 'L': return "NE";
        case 'J': return "NW"; case '7': return "SW"; case 'F': return "SE";
        default: return "";
    }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> g;
    string l;
    while (in >> l) g.push_back(l);
    int H = g.size(), W = g[0].size(), sr = 0, sc = 0;
    for (int r = 0; r < H; r++)
        if (g[r].find('S') != string::npos) { sr = r; sc = g[r].find('S'); }
    int r = 0, c = 0;
    char d = 'N';
    for (char dd : string("NESW")) {
        d = dd;
        r = sr + delta(d).first; c = sc + delta(d).second;
        if (r >= 0 && r < H && c >= 0 && c < W && pipe(g[r][c]).find(opp(d)) != string::npos) break;
    }
    vector<pair<int, int>> pts = {{sr, sc}};
    while (r != sr || c != sc) {
        pts.push_back({r, c});
        for (char x : pipe(g[r][c])) if (x != opp(d)) { d = x; break; }
        r += delta(d).first; c += delta(d).second;
    }
    ll n = pts.size(), area2 = 0;
    for (ll i = 0; i < n; i++) {
        auto p = pts[i], q = pts[(i + 1) % n];
        area2 += (ll)p.first * q.second - (ll)q.first * p.second;
    }
    area2 = llabs(area2);
    printf("%lld\n%lld\n", n / 2, area2 / 2 - n / 2 + 1);
}
