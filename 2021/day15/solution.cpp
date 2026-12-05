// Dijkstra with a priority queue from top-left to bottom-right; part 2 tiles the grid 5x5 with risk wrapping 9 -> 1.
#include <fstream>
#include <iostream>
#include <queue>
#include <string>
#include <tuple>
#include <vector>
using namespace std;

int lowestRisk(const vector<vector<int>>& grid) {
    int h = grid.size(), w = grid[0].size();
    vector<vector<int>> dist(h, vector<int>(w, 1 << 30));
    dist[0][0] = 0;
    priority_queue<tuple<int, int, int>, vector<tuple<int, int, int>>, greater<>> pq;
    pq.push({0, 0, 0});
    int dy[] = {1, -1, 0, 0}, dx[] = {0, 0, 1, -1};
    while (!pq.empty()) {
        auto [d, y, x] = pq.top();
        pq.pop();
        if (y == h - 1 && x == w - 1) return d;
        if (d > dist[y][x]) continue;
        for (int k = 0; k < 4; k++) {
            int ny = y + dy[k], nx = x + dx[k];
            if (ny >= 0 && ny < h && nx >= 0 && nx < w && d + grid[ny][nx] < dist[ny][nx]) {
                dist[ny][nx] = d + grid[ny][nx];
                pq.push({dist[ny][nx], ny, nx});
            }
        }
    }
    return -1;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<vector<int>> grid;
    string line;
    while (getline(in, line)) {
        if (line.empty()) continue;
        vector<int> row;
        for (char c : line) row.push_back(c - '0');
        grid.push_back(row);
    }
    int h = grid.size(), w = grid[0].size();
    vector<vector<int>> big(5 * h, vector<int>(5 * w));
    for (int y = 0; y < 5 * h; y++)
        for (int x = 0; x < 5 * w; x++) big[y][x] = (grid[y % h][x % w] + y / h + x / w - 1) % 9 + 1;
    cout << lowestRisk(grid) << "\n" << lowestRisk(big) << "\n";
}
