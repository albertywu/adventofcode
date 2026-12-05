// For each tree look in 4 directions: visible if all trees on one side are shorter (p1); scenic score = product of view distances (p2).
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::string> g;
    std::string line;
    while (std::getline(in, line))
        if (!line.empty()) g.push_back(line);
    int R = g.size(), C = g[0].size();
    const int dr[4] = {0, 0, 1, -1}, dc[4] = {1, -1, 0, 0};
    long p1 = 0, p2 = 0;
    for (int r = 0; r < R; r++)
        for (int c = 0; c < C; c++) {
            bool visible = false;
            long score = 1;
            for (int d = 0; d < 4; d++) {
                int rr = r + dr[d], cc = c + dc[d], dist = 0;
                bool blocked = false;
                while (rr >= 0 && rr < R && cc >= 0 && cc < C) {
                    dist++;
                    if (g[rr][cc] >= g[r][c]) { blocked = true; break; }
                    rr += dr[d];
                    cc += dc[d];
                }
                if (!blocked) visible = true;
                score *= dist;
            }
            p1 += visible;
            p2 = std::max(p2, score);
        }
    std::cout << p1 << "\n" << p2 << "\n";
}
