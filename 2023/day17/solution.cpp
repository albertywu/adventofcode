// Day 17: Dijkstra over (row, col, axis of last move); each step turns 90 degrees and slides lo..hi cells.
#include <bits/stdc++.h>
using namespace std;

vector<string> grid;
int H, W;

int solve(int lo, int hi) {
    vector<char> done(H * W * 2, 0);
    typedef array<int, 4> S;  // cost, r, c, axis (0 vertical, 1 horizontal)
    priority_queue<S, vector<S>, greater<S>> pq;
    pq.push({0, 0, 0, 0});
    pq.push({0, 0, 0, 1});
    while (!pq.empty()) {
        auto [d, r, c, ax] = pq.top();
        pq.pop();
        int key = (r * W + c) * 2 + ax;
        if (done[key]) continue;
        done[key] = 1;
        if (r == H - 1 && c == W - 1) return d;
        for (int sign : {-1, 1}) {
            int cost = d;
            for (int k = 1; k <= hi; k++) {
                int nr = ax == 0 ? r : r + sign * k, nc = ax == 0 ? c + sign * k : c;
                if (nr < 0 || nr >= H || nc < 0 || nc >= W) break;
                cost += grid[nr][nc] - '0';
                if (k >= lo && !done[(nr * W + nc) * 2 + 1 - ax]) pq.push({cost, nr, nc, 1 - ax});
            }
        }
    }
    return -1;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) if (!line.empty()) grid.push_back(line);
    H = grid.size(); W = grid[0].size();
    printf("%d\n%d\n", solve(1, 3), solve(4, 10));
}
