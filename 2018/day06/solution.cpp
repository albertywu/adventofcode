// Brute force the bounding box: nearest-point ownership (border owners are infinite) and total-distance region.
#include <algorithm>
#include <climits>
#include <cstdio>
#include <cstdlib>
#include <iostream>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    FILE* f = fopen(argc > 1 ? argv[1] : "input.txt", "r");
    vector<pair<int, int>> pts;
    int x, y;
    while (fscanf(f, " %d , %d", &x, &y) == 2) pts.push_back({x, y});
    int n = pts.size();
    int limit = n > 10 ? 10000 : 32;  // the puzzle example uses 32
    int x0 = INT_MAX, x1 = INT_MIN, y0 = INT_MAX, y1 = INT_MIN;
    for (auto& p : pts) {
        x0 = min(x0, p.first); x1 = max(x1, p.first);
        y0 = min(y0, p.second); y1 = max(y1, p.second);
    }
    vector<int> area(n, 0);
    vector<bool> infinite(n, false);
    int region = 0, margin = limit / n + 1;
    for (int yy = y0 - margin; yy <= y1 + margin; yy++)
        for (int xx = x0 - margin; xx <= x1 + margin; xx++) {
            int sum = 0, mn = INT_MAX, cnt = 0, owner = -1;
            for (int i = 0; i < n; i++) {
                int d = abs(xx - pts[i].first) + abs(yy - pts[i].second);
                sum += d;
                if (d < mn) { mn = d; cnt = 1; owner = i; }
                else if (d == mn) cnt++;
            }
            if (sum < limit) region++;
            if (xx >= x0 && xx <= x1 && yy >= y0 && yy <= y1 && cnt == 1) {
                area[owner]++;
                if (xx == x0 || xx == x1 || yy == y0 || yy == y1) infinite[owner] = true;
            }
        }
    int best = 0;
    for (int i = 0; i < n; i++) if (!infinite[i]) best = max(best, area[i]);
    cout << best << "\n" << region << "\n";
}
