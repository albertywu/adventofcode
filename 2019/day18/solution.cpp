// Day 18: reduce the maze to a graph of starts + keys (BFS gives distance and doors on the way), then Dijkstra
// over (robot positions, collected keys). Part 2 splits the vault into four quadrants around the start.
#include <cstdio>
#include <fstream>
#include <map>
#include <queue>
#include <string>
#include <unordered_map>
#include <utility>
#include <vector>

typedef unsigned long long u64;
struct Edge { int key, dist; unsigned need; };

int solve(const std::vector<std::string>& grid) {
    int H = grid.size(), W = grid[0].size();
    std::vector<std::pair<int, int>> starts;
    std::pair<int, int> keyPos[26];
    bool has[26] = {};
    for (int y = 0; y < H; y++)
        for (int x = 0; x < W; x++) {
            char c = grid[y][x];
            if (c == '@') starts.push_back({x, y});
            else if (c >= 'a' && c <= 'z') { keyPos[c - 'a'] = {x, y}; has[c - 'a'] = true; }
        }
    int idx[26], K = 0;
    std::vector<std::pair<int, int>> sources = starts;
    for (int i = 0; i < 26; i++) {
        idx[i] = -1;
        if (has[i]) { idx[i] = K++; sources.push_back(keyPos[i]); }
    }
    int R = starts.size();
    std::vector<std::vector<Edge>> graph;
    for (auto src : sources) {
        std::map<std::pair<int, int>, std::pair<int, unsigned>> seen;
        seen[src] = {0, 0};
        std::vector<std::pair<int, int>> q{src};
        std::vector<Edge> out;
        for (size_t h = 0; h < q.size(); h++) {
            auto p = q[h];
            auto [d, need] = seen[p];
            char c = grid[p.second][p.first];
            if (h > 0 && c >= 'a' && c <= 'z') out.push_back({idx[c - 'a'], d, need});
            const int dxs[4] = {1, -1, 0, 0}, dys[4] = {0, 0, 1, -1};
            for (int k = 0; k < 4; k++) {
                std::pair<int, int> n{p.first + dxs[k], p.second + dys[k]};
                char ch = grid[n.second][n.first];
                if (ch == '#' || seen.count(n)) continue;
                unsigned nn = need;
                if (ch >= 'A' && ch <= 'Z' && idx[ch - 'A'] >= 0) nn |= 1u << idx[ch - 'A'];
                seen[n] = {d + 1, nn};
                q.push_back(n);
            }
        }
        graph.push_back(out);
    }
    u64 full = (1ULL << K) - 1;
    auto pack = [&](const std::vector<int>& pos, u64 mask) {
        u64 v = mask;
        for (int i = 0; i < R; i++) v |= (u64)pos[i] << (K + 5 * i);
        return v;
    };
    std::vector<int> startPos(R);
    for (int i = 0; i < R; i++) startPos[i] = i;
    u64 s0 = pack(startPos, 0);
    std::unordered_map<u64, int> best{{s0, 0}};
    typedef std::pair<int, u64> Item;
    std::priority_queue<Item, std::vector<Item>, std::greater<Item>> heap;
    heap.push({0, s0});
    while (!heap.empty()) {
        auto [d, state] = heap.top();
        heap.pop();
        if (best[state] != d) continue;
        u64 mask = state & full;
        if (mask == full) return d;
        std::vector<int> pos(R);
        for (int i = 0; i < R; i++) pos[i] = state >> (K + 5 * i) & 31;
        for (int i = 0; i < R; i++)
            for (const Edge& e : graph[pos[i]]) {
                if ((mask >> e.key & 1) || (e.need & ~(unsigned)mask)) continue;
                std::vector<int> np = pos;
                np[i] = R + e.key;
                u64 ns = pack(np, mask | 1ULL << e.key);
                int nd = d + e.dist;
                auto it = best.find(ns);
                if (it == best.end() || nd < it->second) { best[ns] = nd; heap.push({nd, ns}); }
            }
    }
    return -1;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::string> grid;
    std::string line;
    while (std::getline(f, line)) if (!line.empty()) grid.push_back(line);
    printf("%d\n", solve(grid));
    int sx = 0, sy = 0;
    for (int y = 0; y < (int)grid.size(); y++) {
        size_t x = grid[y].find('@');
        if (x != std::string::npos) { sx = x; sy = y; }
    }
    const char* patch[3] = {"@#@", "###", "@#@"};
    for (int dy = 0; dy < 3; dy++)
        for (int dx = 0; dx < 3; dx++) grid[sy - 1 + dy][sx - 1 + dx] = patch[dy][dx];
    printf("%d\n", solve(grid));
}
