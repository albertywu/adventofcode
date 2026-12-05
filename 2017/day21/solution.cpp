// Store every rotation/flip of each rule in a map; enhance the grid block by block (5 and 18 iterations).
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>
using namespace std;
using G = vector<string>;

static G rot(const G &g) {
    int n = g.size();
    G out(n, string(n, ' '));
    for (int r = 0; r < n; r++) for (int c = 0; c < n; c++) out[r][c] = g[n - 1 - c][r];
    return out;
}
static G flip(G g) {
    for (auto &row : g) reverse(row.begin(), row.end());
    return g;
}
static G parse(const string &s) {
    G g(1);
    for (char ch : s) { if (ch == '/') g.emplace_back(); else g.back() += ch; }
    return g;
}
static map<G, G> rules;

static long long run(int iters) {
    G g = parse(".#./..#/###");
    for (int it = 0; it < iters; it++) {
        int n = g.size(), k = n % 2 == 0 ? 2 : 3, m = n / k * (k + 1);
        G next(m, string(m, '.'));
        for (int br = 0; br < n / k; br++)
            for (int bc = 0; bc < n / k; bc++) {
                G key;
                for (int i = 0; i < k; i++) key.push_back(g[br * k + i].substr(bc * k, k));
                const G &out = rules[key];
                for (int i = 0; i <= k; i++) for (int j = 0; j <= k; j++) next[br * (k + 1) + i][bc * (k + 1) + j] = out[i][j];
            }
        g = next;
    }
    long long cnt = 0;
    for (auto &row : g) cnt += count(row.begin(), row.end(), '#');
    return cnt;
}

int main(int argc, char **argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) {
        auto pos = line.find(" => ");
        if (pos == string::npos) continue;
        G out = parse(line.substr(pos + 4));
        while (!out.empty() && out.back().empty()) out.pop_back();
        for (auto &r : out) while (!r.empty() && (r.back() == '\r' || r.back() == ' ')) r.pop_back();
        G g = parse(line.substr(0, pos));
        for (int i = 0; i < 4; i++) {
            rules[g] = out;
            rules[flip(g)] = out;
            g = rot(g);
        }
    }
    cout << run(5) << "\n" << run(18) << "\n";
}
