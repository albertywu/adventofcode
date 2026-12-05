// Day 17: simulate Tetris-like rocks with row bitmasks; for 10^12 rocks detect a repeat of
// (rock kind, jet index, top 40 rows) and extrapolate the height gained per cycle.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

const vector<vector<int>> SHAPES = {
    {0b0011110},
    {0b0001000, 0b0011100, 0b0001000},
    {0b0011100, 0b0000100, 0b0000100},
    {0b0010000, 0b0010000, 0b0010000, 0b0010000},
    {0b0011000, 0b0011000},
};
string jets;

ll heightAfter(ll n) {
    vector<int> rows;
    size_t j = 0;
    ll extra = 0, i = 0;
    map<string, pair<ll, ll>> seen;
    auto hit = [&](const vector<int>& sh, size_t y) {
        for (size_t k = 0; k < sh.size(); k++)
            if (y + k < rows.size() && (rows[y + k] & sh[k])) return true;
        return false;
    };
    while (i < n) {
        vector<int> shape = SHAPES[i % 5];
        size_t y = rows.size() + 3;
        for (;;) {
            char push = jets[j];
            j = (j + 1) % jets.size();
            vector<int> moved = shape;
            bool ok = true;
            for (auto& r : moved) {
                if (push == '<') { if (r & 0b1000000) ok = false; r <<= 1; }
                else { if (r & 1) ok = false; r >>= 1; }
            }
            if (ok && !hit(moved, y)) shape = moved;
            if (y > 0 && !hit(shape, y - 1)) y--; else break;
        }
        for (size_t k = 0; k < shape.size(); k++) {
            if (y + k < rows.size()) rows[y + k] |= shape[k];
            else rows.push_back(shape[k]);
        }
        i++;
        string key = to_string(i % 5) + "," + to_string(j);
        for (size_t k = rows.size() > 40 ? rows.size() - 40 : 0; k < rows.size(); k++) key += "," + to_string(rows[k]);
        auto it = seen.find(key);
        if (it != seen.end() && extra == 0) {
            ll cycles = (n - i) / (i - it->second.first);
            extra = cycles * ((ll)rows.size() - it->second.second);
            i += cycles * (i - it->second.first);
        } else seen[key] = {i, (ll)rows.size()};
    }
    return (ll)rows.size() + extra;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    f >> jets;
    printf("%lld\n%lld\n", heightAfter(2022), heightAfter(1000000000000LL));
}
