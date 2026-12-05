// Day 14: simulate falling sand on a grid; part 1 stops when sand falls past the lowest rock, part 2 adds a floor.
#include <bits/stdc++.h>
using namespace std;

const int W = 1200, H = 400;
static bool rocks[W][H];
int maxy = 0;

int simulate(bool floor) {
    static bool blocked[W][H];
    memcpy(blocked, rocks, sizeof(rocks));
    int count = 0;
    vector<pair<int, int>> path = {{500, 0}};
    while (!path.empty()) {
        auto [x, y] = path.back();
        if (!floor && y > maxy) break;
        bool moved = false;
        for (int nx : {x, x - 1, x + 1}) {
            int ny = y + 1;
            if (!blocked[nx][ny] && !(floor && ny == maxy + 2)) {
                path.push_back({nx, ny});
                moved = true;
                break;
            }
        }
        if (!moved) {
            blocked[x][y] = true;
            count++;
            path.pop_back();
        }
    }
    return count;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(f, line)) {
        if (line.find_first_not_of(" \r\t") == string::npos) continue;
        vector<pair<int, int>> pts;
        stringstream ss(line);
        int x, y;
        char c;
        string arrow;
        while (ss >> x >> c >> y) {
            pts.push_back({x, y});
            ss >> arrow;
        }
        for (size_t i = 0; i + 1 < pts.size(); i++) {
            auto [x1, y1] = pts[i];
            auto [x2, y2] = pts[i + 1];
            for (int a = min(x1, x2); a <= max(x1, x2); a++)
                for (int b = min(y1, y2); b <= max(y1, y2); b++) {
                    rocks[a][b] = true;
                    maxy = max(maxy, b);
                }
        }
    }
    printf("%d\n%d\n", simulate(false), simulate(true));
}
