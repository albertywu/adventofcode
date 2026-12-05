// Simulate pushes on the grid. Part 2 widens the map; a push collects every cell that must move (BFS).
#include <bits/stdc++.h>
using namespace std;

string moves;

long long run(const vector<string>& rows, char boxch) {
    vector<string> g = rows;
    int r = 0, c = 0;
    for (int i = 0; i < (int)g.size(); i++)
        for (int j = 0; j < (int)g[i].size(); j++)
            if (g[i][j] == '@') r = i, c = j;
    for (char m : moves) {
        int dr = m == '^' ? -1 : m == 'v' ? 1 : 0, dc = m == '<' ? -1 : m == '>' ? 1 : 0;
        vector<pair<int, int>> todo = {{r, c}};
        set<pair<int, int>> seen = {{r, c}};
        bool ok = true;
        for (size_t i = 0; i < todo.size() && ok; i++) {
            int ny = todo[i].first + dr, nx = todo[i].second + dc;
            vector<pair<int, int>> nxt;
            char ch = g[ny][nx];
            if (ch == '#') ok = false;
            else if (ch == 'O') nxt = {{ny, nx}};
            else if (ch == '[') { nxt = {{ny, nx}}; if (dc == 0) nxt.push_back({ny, nx + 1}); }
            else if (ch == ']') { nxt = {{ny, nx}}; if (dc == 0) nxt.push_back({ny, nx - 1}); }
            for (auto& p : nxt) if (seen.insert(p).second) todo.push_back(p);
        }
        if (!ok) continue;
        vector<char> vals;
        for (auto& p : todo) vals.push_back(g[p.first][p.second]);
        for (auto& p : todo) g[p.first][p.second] = '.';
        for (size_t i = 0; i < todo.size(); i++) g[todo[i].first + dr][todo[i].second + dc] = vals[i];
        r += dr; c += dc;
    }
    long long sum = 0;
    for (int y = 0; y < (int)g.size(); y++)
        for (int x = 0; x < (int)g[y].size(); x++)
            if (g[y][x] == boxch) sum += 100 * y + x;
    return sum;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<string> rows, wide;
    while (getline(f, line) && !line.empty()) rows.push_back(line);
    while (getline(f, line)) moves += line;
    for (auto& row : rows) {
        string w;
        for (char ch : row) w += ch == '#' ? "##" : ch == 'O' ? "[]" : ch == '.' ? ".." : "@.";
        wide.push_back(w);
    }
    printf("%lld\n%lld\n", run(rows, 'O'), run(wide, '['));
}
