// Flood-fill regions; perimeter = plot edges facing a different plant, sides = number of region corners.
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

vector<string> g;
int R, C;

char at(int r, int c) { return (r >= 0 && r < R && c >= 0 && c < C) ? g[r][c] : 0; }

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (in >> line) g.push_back(line);
    R = g.size();
    C = g[0].size();
    vector<vector<bool>> seen(R, vector<bool>(C, false));
    const int orth[4][2] = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}};
    const int diag[4][2] = {{1, 1}, {1, -1}, {-1, 1}, {-1, -1}};
    long long p1 = 0, p2 = 0;
    for (int sr = 0; sr < R; sr++)
        for (int sc = 0; sc < C; sc++) {
            if (seen[sr][sc]) continue;
            char ch = g[sr][sc];
            seen[sr][sc] = true;
            vector<pair<int, int>> stack{{sr, sc}}, cells;
            while (!stack.empty()) {
                auto [r, c] = stack.back();
                stack.pop_back();
                cells.push_back({r, c});
                for (auto& d : orth) {
                    int nr = r + d[0], nc = c + d[1];
                    if (at(nr, nc) == ch && !seen[nr][nc]) {
                        seen[nr][nc] = true;
                        stack.push_back({nr, nc});
                    }
                }
            }
            long long perim = 0, corners = 0;
            for (auto [r, c] : cells) {
                for (auto& d : orth)
                    if (at(r + d[0], c + d[1]) != ch) perim++;
                // corners: for each diagonal direction, check the two orthogonal neighbours and the diagonal
                for (auto& d : diag) {
                    bool a = at(r + d[0], c) == ch, b = at(r, c + d[1]) == ch, dd = at(r + d[0], c + d[1]) == ch;
                    if ((!a && !b) || (a && b && !dd)) corners++;
                }
            }
            p1 += (long long)cells.size() * perim;
            p2 += (long long)cells.size() * corners;
        }
    cout << p1 << "\n" << p2 << "\n";
}
