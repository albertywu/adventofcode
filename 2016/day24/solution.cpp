// BFS from each numbered location for pairwise distances, then bitmask DP (TSP) for path and return-trip.
#include <algorithm>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <queue>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> grid;
    string line;
    while (in >> line) grid.push_back(line);
    int H = grid.size(), W = grid[0].size();
    vector<pair<int, int>> pts(10);
    int n = 0;
    for (int y = 0; y < H; y++)
        for (int x = 0; x < W; x++)
            if (isdigit(grid[y][x])) { pts[grid[y][x] - '0'] = {x, y}; n++; }
    vector<vector<int>> d(n, vector<int>(n));
    for (int i = 0; i < n; i++) {
        vector<int> dist(W * H, -1);
        dist[pts[i].second * W + pts[i].first] = 0;
        queue<pair<int, int>> q;
        q.push(pts[i]);
        while (!q.empty()) {
            auto [x, y] = q.front();
            q.pop();
            const int dx[] = {1, -1, 0, 0}, dy[] = {0, 0, 1, -1};
            for (int k = 0; k < 4; k++) {
                int nx = x + dx[k], ny = y + dy[k];
                if (grid[ny][nx] != '#' && dist[ny * W + nx] < 0) {
                    dist[ny * W + nx] = dist[y * W + x] + 1;
                    q.push({nx, ny});
                }
            }
        }
        for (int j = 0; j < n; j++) d[i][j] = dist[pts[j].second * W + pts[j].first];
    }
    const int INF = 1 << 30;
    int full = (1 << n) - 1;
    vector<vector<int>> dp(full + 1, vector<int>(n, INF));
    dp[1][0] = 0;
    for (int mask = 0; mask <= full; mask++)
        for (int last = 0; last < n; last++) {
            int cur = dp[mask][last];
            if (cur == INF) continue;
            for (int nxt = 0; nxt < n; nxt++)
                if (!(mask >> nxt & 1)) {
                    int m2 = mask | 1 << nxt;
                    dp[m2][nxt] = min(dp[m2][nxt], cur + d[last][nxt]);
                }
        }
    int p1 = INF, p2 = INF;
    for (int i = 0; i < n; i++) {
        p1 = min(p1, dp[full][i]);
        p2 = min(p2, dp[full][i] + d[i][0]);
    }
    printf("%d\n%d\n", p1, p2);
}
