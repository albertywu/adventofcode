// Sparse Conway cubes: coordinates packed in one integer (6 bits each); count neighbours of active cells.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
size_t run(const vector<string>& grid, int dim) {
    vector<ll> pw(dim, 1);
    for (int i = 1; i < dim; i++) pw[i] = pw[i - 1] * 64;
    ll base = 0;
    for (int i = 0; i < dim; i++) base += 16 * pw[i];
    unordered_set<ll> active;
    for (size_t y = 0; y < grid.size(); y++)
        for (size_t x = 0; x < grid[y].size(); x++)
            if (grid[y][x] == '#') active.insert(base + x + y * 64);
    vector<ll> deltas = {0};
    for (int i = 0; i < dim; i++) {
        vector<ll> nd;
        for (ll a : deltas) for (int d = -1; d <= 1; d++) nd.push_back(a + d * pw[i]);
        deltas = nd;
    }
    deltas.erase(remove(deltas.begin(), deltas.end(), 0), deltas.end());
    for (int it = 0; it < 6; it++) {
        unordered_map<ll, int> cnt;
        for (ll p : active) for (ll d : deltas) cnt[p + d]++;
        unordered_set<ll> next;
        for (auto& [p, n] : cnt) if (n == 3 || (n == 2 && active.count(p))) next.insert(p);
        active = next;
    }
    return active.size();
}
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> grid;
    string s;
    while (in >> s) grid.push_back(s);
    printf("%zu\n%zu\n", run(grid, 3), run(grid, 4));
}
