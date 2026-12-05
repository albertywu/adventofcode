// Part 1: low points are cells lower than all 4 neighbours (risk = height+1). Part 2: flood-fill basins (regions
// separated by 9s) and multiply the three largest sizes.
#include <algorithm>
#include <fstream>
#include <functional>
#include <iostream>
#include <string>
#include <utility>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<string> g;
    string s;
    while (f >> s) g.push_back(s);
    int H = g.size(), W = g[0].size();
    const int dr[] = {1, -1, 0, 0}, dc[] = {0, 0, 1, -1};

    long long p1 = 0;
    for (int r = 0; r < H; r++)
        for (int c = 0; c < W; c++) {
            bool low = true;
            for (int k = 0; k < 4; k++) {
                int a = r + dr[k], b = c + dc[k];
                if (a >= 0 && a < H && b >= 0 && b < W && g[a][b] <= g[r][c]) low = false;
            }
            if (low) p1 += g[r][c] - '0' + 1;
        }
    cout << p1 << "\n";

    vector<vector<bool>> seen(H, vector<bool>(W, false));
    vector<long long> sizes;
    for (int r = 0; r < H; r++)
        for (int c = 0; c < W; c++) {
            if (g[r][c] == '9' || seen[r][c]) continue;
            seen[r][c] = true;
            vector<pair<int, int>> stack = {{r, c}};
            long long n = 0;
            while (!stack.empty()) {
                auto [cr, cc] = stack.back();
                stack.pop_back();
                n++;
                for (int k = 0; k < 4; k++) {
                    int a = cr + dr[k], b = cc + dc[k];
                    if (a >= 0 && a < H && b >= 0 && b < W && g[a][b] != '9' && !seen[a][b]) {
                        seen[a][b] = true;
                        stack.push_back({a, b});
                    }
                }
            }
            sizes.push_back(n);
        }
    sort(sizes.rbegin(), sizes.rend());
    cout << sizes[0] * sizes[1] * sizes[2] << "\n";
}
