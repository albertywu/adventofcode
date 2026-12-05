// Per region: reject if present cells exceed the area, accept if every present fits in its own
// 3x3 block, otherwise exact backtracking (fill the first free cell with a piece, or leave it empty).
#include <bits/stdc++.h>
using namespace std;
typedef pair<int, int> Cell;
vector<vector<Cell>> shapes;
vector<vector<vector<Cell>>> orients;

vector<vector<Cell>> orientations(vector<Cell> cur) {
    set<vector<Cell>> seen;
    for (int f = 0; f < 2; f++) {
        for (int k = 0; k < 4; k++) {
            for (auto& p : cur) p = {p.second, -p.first};
            int mr = INT_MAX, mc = INT_MAX;
            for (auto& p : cur) { mr = min(mr, p.first); mc = min(mc, p.second); }
            vector<Cell> norm;
            for (auto& p : cur) norm.push_back({p.first - mr, p.second - mc});
            sort(norm.begin(), norm.end());
            seen.insert(norm);
        }
        for (auto& p : cur) p = {p.first, -p.second};
    }
    vector<vector<Cell>> out;
    for (auto& o : seen) {
        vector<Cell> rel;
        for (auto& p : o) rel.push_back({p.first - o[0].first, p.second - o[0].second});
        out.push_back(rel);
    }
    return out;
}

int W, H;
vector<char> grid;
vector<int> counts;

bool rec(int pos, int slack) {
    int n = W * H;
    while (pos < n && grid[pos]) pos++;
    bool done = true;
    for (int x : counts) if (x) done = false;
    if (done) return true;
    if (pos >= n) return false;
    int r = pos / W, c = pos % W;
    for (size_t k = 0; k < counts.size(); k++) {
        if (!counts[k]) continue;
        for (auto& o : orients[k]) {
            vector<int> cells;
            bool ok = true;
            for (auto& d : o) {
                int rr = r + d.first, cc = c + d.second;
                if (rr < 0 || rr >= H || cc < 0 || cc >= W || grid[rr * W + cc]) { ok = false; break; }
                cells.push_back(rr * W + cc);
            }
            if (!ok) continue;
            for (int x : cells) grid[x] = 1;
            counts[k]--;
            bool res = rec(pos + 1, slack);
            counts[k]++;
            for (int x : cells) grid[x] = 0;
            if (res) return true;
        }
    }
    if (slack > 0) {
        grid[pos] = 1;
        bool res = rec(pos + 1, slack - 1);
        grid[pos] = 0;
        return res;
    }
    return false;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines; string l;
    while (getline(in, l)) lines.push_back(l);
    // shapes: "N:" header followed by rows
    for (size_t i = 0; i < lines.size(); i++) {
        const string& s = lines[i];
        if (!s.empty() && s.back() == ':' && s.find('x') == string::npos) {
            vector<Cell> cells;
            for (int r = 0; i + 1 + r < lines.size() && !lines[i + 1 + r].empty(); r++)
                for (size_t c = 0; c < lines[i + 1 + r].size(); c++)
                    if (lines[i + 1 + r][c] == '#') cells.push_back({r, (int)c});
            shapes.push_back(cells);
        }
    }
    for (auto& s : shapes) orients.push_back(orientations(s));
    int p1 = 0;
    for (auto& s : lines) {
        int w, h, off;
        if (sscanf(s.c_str(), "%dx%d:%n", &w, &h, &off) < 2) continue;
        stringstream ss(s.substr(off));
        counts.clear(); int x;
        while (ss >> x) counts.push_back(x);
        int area = 0, total = 0;
        for (size_t i = 0; i < counts.size(); i++) { area += counts[i] * shapes[i].size(); total += counts[i]; }
        if (area > w * h) continue;
        if ((w / 3) * (h / 3) >= total) { p1++; continue; }
        W = w; H = h; grid.assign(w * h, 0);
        if (rec(0, w * h - area)) p1++;
    }
    printf("%d\n*\n", p1);
}
