// Day 20: BFS over the maze with portals as unit-cost edges. Part 2 adds a recursion level: inner portals go
// one level deeper, outer portals one level up (not allowed at level 0), and AA/ZZ only count at level 0.
#include <cstdio>
#include <fstream>
#include <map>
#include <queue>
#include <set>
#include <string>
#include <tuple>
#include <utility>
#include <vector>

typedef std::pair<int, int> P;
std::vector<std::string> grid;
int W = 0, H = 0;
std::map<P, P> warp;
std::map<std::string, std::vector<P>> cells;
const int DX[4] = {1, -1, 0, 0}, DY[4] = {0, 0, 1, -1};

char at(int x, int y) { return x >= 0 && x < W && y >= 0 && y < H ? grid[y][x] : ' '; }
bool isUpper(char c) { return c >= 'A' && c <= 'Z'; }
bool outer(P p) { return p.first <= 2 || p.second <= 2 || p.first >= W - 3 || p.second >= H - 3; }

int bfs(P start, P end, bool recursive) {
    int maxLevel = cells.size() + 1;
    std::set<std::pair<P, int>> seen{{start, 0}};
    std::queue<std::tuple<P, int, int>> q;
    q.push({start, 0, 0});
    while (!q.empty()) {
        auto [p, lv, d] = q.front();
        q.pop();
        if (p == end && lv == 0) return d;
        std::vector<std::pair<P, int>> nxt;
        for (int k = 0; k < 4; k++) {
            P n{p.first + DX[k], p.second + DY[k]};
            if (at(n.first, n.second) == '.') nxt.push_back({n, lv});
        }
        auto w = warp.find(p);
        if (w != warp.end()) {
            int nl = recursive ? lv + (outer(p) ? -1 : 1) : lv;
            if (nl >= 0 && nl <= maxLevel) nxt.push_back({w->second, nl});
        }
        for (auto& s : nxt)
            if (seen.insert(s).second) q.push({s.first, s.second, d + 1});
    }
    return -1;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::string> lines;
    std::string line;
    while (std::getline(f, line)) lines.push_back(line);
    while (!lines.empty() && lines.back().find_first_not_of(" \r") == std::string::npos) lines.pop_back();
    H = lines.size();
    for (auto& l : lines) W = std::max<int>(W, l.size());
    for (auto& l : lines) grid.push_back(l + std::string(W - l.size(), ' '));
    for (int y = 0; y < H; y++)
        for (int x = 0; x < W; x++) {
            if (grid[y][x] != '.') continue;
            for (int k = 0; k < 4; k++) {
                char a = at(x + DX[k], y + DY[k]), b = at(x + 2 * DX[k], y + 2 * DY[k]);
                if (isUpper(a) && isUpper(b)) {
                    std::string lab = DX[k] + DY[k] > 0 ? std::string{a, b} : std::string{b, a};
                    cells[lab].push_back({x, y});
                }
            }
        }
    for (auto& [lab, c] : cells)
        if (c.size() == 2) { warp[c[0]] = c[1]; warp[c[1]] = c[0]; }
    P start = cells["AA"][0], end = cells["ZZ"][0];
    printf("%d\n%d\n", bfs(start, end, false), bfs(start, end, true));
}
