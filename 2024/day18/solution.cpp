// Part 1: BFS after the first 1024 bytes fall. Part 2: binary search for the first byte that cuts off the exit.
#include <bits/stdc++.h>
using namespace std;

vector<pair<int, int>> bytesList;
int N;

int steps(int k) {
    vector<char> blocked(N * N, 0), seen(N * N, 0);
    for (int i = 0; i < k; i++) blocked[bytesList[i].second * N + bytesList[i].first] = 1;
    queue<array<int, 3>> q;
    q.push({0, 0, 0});
    seen[0] = 1;
    while (!q.empty()) {
        auto [x, y, d] = q.front(); q.pop();
        if (x == N - 1 && y == N - 1) return d;
        int dx[4] = {1, -1, 0, 0}, dy[4] = {0, 0, 1, -1};
        for (int i = 0; i < 4; i++) {
            int nx = x + dx[i], ny = y + dy[i];
            if (nx >= 0 && nx < N && ny >= 0 && ny < N && !blocked[ny * N + nx] && !seen[ny * N + nx]) {
                seen[ny * N + nx] = 1;
                q.push({nx, ny, d + 1});
            }
        }
    }
    return -1;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    int x, y;
    char comma;
    while (f >> x >> comma >> y) bytesList.push_back({x, y});
    int K = 1024;
    N = 71;
    if (bytesList.size() < 100) N = 7, K = 12;
    printf("%d\n", steps(K));
    int lo = 0, hi = bytesList.size();  // steps(lo) reachable, steps(hi) unreachable
    while (hi - lo > 1) {
        int mid = (lo + hi) / 2;
        if (steps(mid) < 0) hi = mid; else lo = mid;
    }
    printf("%d,%d\n", bytesList[hi - 1].first, bytesList[hi - 1].second);
}
