// Day 11: cellular automaton on seats. Part 1 counts 8 neighbours (leave at 4); part 2 looks along each ray to the first seat (leave at 5).
#include <bits/stdc++.h>
using namespace std;

vector<string> grid;
int H, W;

bool inside(int y, int x) { return y >= 0 && y < H && x >= 0 && x < W; }

int settle(bool sight, int limit) {
    vector<pair<int, int>> seats;
    vector<int> idx(H * W, -1);
    for (int y = 0; y < H; y++)
        for (int x = 0; x < W; x++)
            if (grid[y][x] != '.') { idx[y * W + x] = seats.size(); seats.push_back({y, x}); }
    vector<vector<int>> nb(seats.size());
    for (size_t i = 0; i < seats.size(); i++)
        for (int dy = -1; dy <= 1; dy++)
            for (int dx = -1; dx <= 1; dx++) {
                if (!dy && !dx) continue;
                int ny = seats[i].first + dy, nx = seats[i].second + dx;
                while (sight && inside(ny, nx) && grid[ny][nx] == '.') { ny += dy; nx += dx; }
                if (inside(ny, nx) && grid[ny][nx] != '.') nb[i].push_back(idx[ny * W + nx]);
            }
    vector<char> occ(seats.size(), 0);
    for (;;) {
        vector<char> next(seats.size());
        for (size_t i = 0; i < seats.size(); i++) {
            int n = 0;
            for (int j : nb[i]) n += occ[j];
            next[i] = occ[i] ? n < limit : n == 0;
        }
        if (next == occ) return count(occ.begin(), occ.end(), 1);
        occ = next;
    }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l;
    while (in >> l) grid.push_back(l);
    H = grid.size(); W = grid[0].size();
    printf("%d\n%d\n", settle(false, 4), settle(true, 5));
}
