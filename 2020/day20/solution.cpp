// Backtracking jigsaw over the 8 orientations of every tile; part 1 = corner id product, part 2 = sea monster scan.
#include <bits/stdc++.h>
using namespace std;
typedef vector<string> Grid;
typedef long long ll;
Grid rot(const Grid& g) {
    Grid out(g[0].size(), string(g.size(), ' '));
    for (size_t c = 0; c < g[0].size(); c++)
        for (size_t r = 0; r < g.size(); r++) out[c][r] = g[g.size() - 1 - r][c];
    return out;
}
Grid flip(Grid g) {
    for (auto& row : g) reverse(row.begin(), row.end());
    return g;
}
vector<Grid> orients(Grid g) {
    vector<Grid> out;
    for (int i = 0; i < 4; i++) {
        out.push_back(g);
        out.push_back(flip(g));
        g = rot(g);
    }
    return out;
}
string col(const Grid& g, int i) {
    string s;
    for (auto& row : g) s += row[i];
    return s;
}
vector<vector<Grid>> ors;
vector<pair<int, int>> placed;
vector<bool> used;
int n, side;
const Grid& get(int pos) { return ors[placed[pos].first][placed[pos].second]; }
bool solve(int pos) {
    if (pos == n) return true;
    int r = pos / side, c = pos % side;
    for (int t = 0; t < n; t++) {
        if (used[t]) continue;
        for (int o = 0; o < 8; o++) {
            const Grid& g = ors[t][o];
            if (c && col(get(pos - 1), g[0].size() - 1) != col(g, 0)) continue;
            if (r && get(pos - side).back() != g[0]) continue;
            used[t] = true;
            placed[pos] = {t, o};
            if (solve(pos + 1)) return true;
            used[t] = false;
        }
    }
    return false;
}
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<ll> ids;
    string line;
    while (getline(in, line)) {
        if (line.empty()) continue;
        ids.push_back(stoll(line.substr(5, line.size() - 6)));
        Grid g;
        while (getline(in, line) && !line.empty()) g.push_back(line);
        ors.push_back(orients(g));
    }
    n = ids.size();
    side = 0;
    while (side * side < n) side++;
    placed.assign(n, {0, 0});
    used.assign(n, false);
    solve(0);
    ll p = 1;
    for (int pos : {0, side - 1, n - side, n - 1}) p *= ids[placed[pos].first];
    printf("%lld\n", p);
    Grid image;
    for (int r = 0; r < side; r++)
        for (int k = 1; k < 9; k++) {
            string s;
            for (int c = 0; c < side; c++) s += get(r * side + c)[k].substr(1, 8);
            image.push_back(s);
        }
    Grid monster = {"                  # ", "#    ##    ##    ###", " #  #  #  #  #  #   "};
    vector<pair<int, int>> cells;
    for (int r = 0; r < 3; r++)
        for (int c = 0; c < (int)monster[r].size(); c++)
            if (monster[r][c] == '#') cells.push_back({r, c});
    int total = 0;
    for (auto& row : image) total += count(row.begin(), row.end(), '#');
    for (auto& g : orients(image)) {
        set<pair<int, int>> hit;
        for (size_t r = 0; r + 2 < g.size(); r++)
            for (size_t c = 0; c + 19 < g[0].size(); c++) {
                bool ok = true;
                for (auto [dr, dc] : cells) ok = ok && g[r + dr][c + dc] == '#';
                if (ok) for (auto [dr, dc] : cells) hit.insert({r + dr, c + dc});
            }
        if (!hit.empty()) {
            printf("%d\n", total - (int)hit.size());
            break;
        }
    }
}
