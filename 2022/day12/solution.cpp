// One BFS from E walking downhill in reverse (can step to neighbor if its height >= current-1): p1 = distance to S, p2 = nearest 'a'.
#include <fstream>
#include <iostream>
#include <queue>
#include <string>
#include <utility>
#include <vector>

int height(char ch) { return ch == 'S' ? 'a' : ch == 'E' ? 'z' : ch; }

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::string> g;
    std::string line;
    while (std::getline(in, line))
        if (!line.empty()) g.push_back(line);
    int R = g.size(), C = g[0].size();
    std::pair<int, int> s, e;
    for (int r = 0; r < R; r++)
        for (int c = 0; c < C; c++) {
            if (g[r][c] == 'S') s = {r, c};
            if (g[r][c] == 'E') e = {r, c};
        }
    std::vector<std::vector<int>> dist(R, std::vector<int>(C, -1));
    dist[e.first][e.second] = 0;
    std::queue<std::pair<int, int>> q;
    q.push(e);
    int p1 = -1, p2 = -1;
    const int dr[4] = {1, -1, 0, 0}, dc[4] = {0, 0, 1, -1};
    while (!q.empty()) {
        auto [r, c] = q.front();
        q.pop();
        int h = height(g[r][c]);
        if (r == s.first && c == s.second) p1 = dist[r][c];
        if (p2 < 0 && h == 'a') p2 = dist[r][c];
        for (int d = 0; d < 4; d++) {
            int nr = r + dr[d], nc = c + dc[d];
            if (nr < 0 || nc < 0 || nr >= R || nc >= C || dist[nr][nc] >= 0) continue;
            if (height(g[nr][nc]) >= h - 1) {
                dist[nr][nc] = dist[r][c] + 1;
                q.push({nr, nc});
            }
        }
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
