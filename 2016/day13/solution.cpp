// BFS over the implicit maze; part 1 = steps to (31,39), part 2 = cells reachable within 50 steps.
#include <bit>
#include <cstdio>
#include <fstream>
#include <map>
#include <queue>
#include <utility>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    long long fav; in >> fav;
    auto isOpen = [&](long long x, long long y) {
        return popcount((unsigned long long)(x*x + 3*x + 2*x*y + y + y*y + fav)) % 2 == 0;
    };
    map<pair<int,int>, int> dist;
    dist[{1, 1}] = 0;
    queue<pair<int,int>> q; q.push({1, 1});
    while (!q.empty()) {
        auto [x, y] = q.front(); q.pop();
        int d = dist[{x, y}];
        int dx[] = {1, -1, 0, 0}, dy[] = {0, 0, 1, -1};
        for (int k = 0; k < 4; k++) {
            int nx = x + dx[k], ny = y + dy[k];
            if (nx >= 0 && ny >= 0 && !dist.count({nx, ny}) && isOpen(nx, ny)) {
                dist[{nx, ny}] = d + 1;
                if (d + 1 < 200) q.push({nx, ny});
            }
        }
    }
    int cnt = 0;
    for (auto& [p, d] : dist) if (d <= 50) cnt++;
    printf("%d\n%d\n", dist[{31, 39}], cnt);
}
