// Day 24: BFS by minute over the set of reachable cells; a cell is blocked at time t if a blizzard that started in
// its row/column has wrapped onto it (checked with modular arithmetic). Part 2 = start->end->start->end.
#include <bits/stdc++.h>
using namespace std;
typedef pair<int, int> P;

vector<string> g;
int H, W;
P start_, end_;

int mod(int a, int m) { return ((a % m) + m) % m; }

bool freeCell(int r, int c, int t) {
    if (P{r, c} == start_ || P{r, c} == end_) return true;
    if (r < 1 || r > H || c < 1 || c > W) return false;
    int i = r - 1, j = c - 1;
    return g[r][1 + mod(j - t, W)] != '>' && g[r][1 + mod(j + t, W)] != '<' &&
           g[1 + mod(i + t, H)][c] != '^' && g[1 + mod(i - t, H)][c] != 'v';
}

int trip(P a, P b, int t) {
    set<P> cur = {a};
    while (!cur.count(b)) {
        t++;
        set<P> next;
        for (auto [r, c] : cur)
            for (auto [dr, dc] : {P{0, 0}, P{1, 0}, P{-1, 0}, P{0, 1}, P{0, -1}})
                if (freeCell(r + dr, c + dc, t)) next.insert({r + dr, c + dc});
        cur = next;
    }
    return t;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) if (!line.empty()) g.push_back(line);
    H = g.size() - 2; W = g[0].size() - 2;
    start_ = {0, (int)g[0].find('.')};
    end_ = {H + 1, (int)g.back().find('.')};
    int t1 = trip(start_, end_, 0);
    printf("%d\n", t1);
    printf("%d\n", trip(start_, end_, trip(end_, start_, t1)));
}
