// Walk the single path to get each track cell's distance; a cheat of length d<=L from a to b saves dist[b]-dist[a]-d.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<string> g;
    string line;
    while (f >> line) g.push_back(line);
    int H = g.size(), W = g[0].size();
    vector<int> dist(H * W, -1);
    int s = 0;
    for (int r = 0; r < H; r++)
        for (int c = 0; c < W; c++)
            if (g[r][c] == 'S') s = r * W + c;
    dist[s] = 0;
    vector<int> q{s};
    int dr4[] = {1, -1, 0, 0}, dc4[] = {0, 0, 1, -1};
    for (size_t i = 0; i < q.size(); i++) {
        int p = q[i], r = p / W, c = p % W;
        for (int k = 0; k < 4; k++) {
            int nr = r + dr4[k], nc = c + dc4[k];
            if (g[nr][nc] != '#' && dist[nr * W + nc] < 0) {
                dist[nr * W + nc] = dist[p] + 1;
                q.push_back(nr * W + nc);
            }
        }
    }
    auto count = [&](int L) {
        long t = 0;
        for (int p : q) {
            int r = p / W, c = p % W;
            for (int dr = -L; dr <= L; dr++) {
                int nr = r + dr;
                if (nr < 0 || nr >= H) continue;
                int rem = L - abs(dr);
                for (int dc = -rem; dc <= rem; dc++) {
                    int nc = c + dc, m = abs(dr) + abs(dc);
                    if (m < 2 || nc < 0 || nc >= W) continue;
                    int e = dist[nr * W + nc];
                    if (e >= 0 && e - dist[p] - m >= 100) t++;
                }
            }
        }
        return t;
    };
    printf("%ld\n%ld\n", count(2), count(20));
}
