// Day 23: compress the maze into a graph of junctions (edge = corridor length), then DFS for the longest simple path. Part 1 obeys slopes, part 2 ignores them.
#include <bits/stdc++.h>
using namespace std;
typedef pair<int, int> Pt;

vector<string> grid;
int H, W;

vector<Pt> neighbors(Pt p, bool slopes) {
    vector<Pt> moves = {{0, 1}, {0, -1}, {1, 0}, {-1, 0}};
    if (slopes) {
        char ch = grid[p.first][p.second];
        if (ch == '>') moves = {{0, 1}};
        else if (ch == '<') moves = {{0, -1}};
        else if (ch == '^') moves = {{-1, 0}};
        else if (ch == 'v') moves = {{1, 0}};
    }
    vector<Pt> out;
    for (auto [dr, dc] : moves) {
        int nr = p.first + dr, nc = p.second + dc;
        if (nr >= 0 && nr < H && nc >= 0 && nc < W && grid[nr][nc] != '#') out.push_back({nr, nc});
    }
    return out;
}

vector<vector<pair<int, int>>> edges;
vector<char> seen;
int goal, best;

void dfs(int u, int dist) {
    if (u == goal) { best = max(best, dist); return; }
    for (auto [v, w] : edges[u])
        if (!seen[v]) { seen[v] = 1; dfs(v, dist + w); seen[v] = 0; }
}

int longest(bool slopes, Pt start, Pt end) {
    map<Pt, int> ids;
    vector<Pt> nodes;
    auto add = [&](Pt p) { if (!ids.count(p)) { ids[p] = nodes.size(); nodes.push_back(p); } };
    add(start); add(end);
    for (int r = 0; r < H; r++)
        for (int c = 0; c < W; c++)
            if (grid[r][c] != '#' && neighbors({r, c}, false).size() > 2) add({r, c});
    edges.assign(nodes.size(), {});
    for (size_t id = 0; id < nodes.size(); id++) {
        for (Pt first : neighbors(nodes[id], slopes)) {
            Pt prev = nodes[id], cur = first;
            int length = 1;
            while (!ids.count(cur)) {
                vector<Pt> nxt;
                for (Pt n : neighbors(cur, slopes)) if (n != prev) nxt.push_back(n);
                if (nxt.empty()) break;
                prev = cur; cur = nxt[0]; length++;
            }
            if (ids.count(cur)) edges[id].push_back({ids[cur], length});
        }
    }
    goal = ids[end];
    best = -1;
    seen.assign(nodes.size(), 0);
    seen[ids[start]] = 1;
    dfs(ids[start], 0);
    return best;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) if (!line.empty()) grid.push_back(line);
    H = grid.size(); W = grid[0].size();
    Pt start = {0, (int)grid[0].find('.')}, end = {H - 1, (int)grid[H - 1].find('.')};
    printf("%d\n", longest(true, start, end));
    printf("%d\n", longest(false, start, end));
}
