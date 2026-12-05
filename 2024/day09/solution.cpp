// Day 9: part 1 compacts block by block with two pointers; part 2 moves whole files (highest id first) into the leftmost fitting gap.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string s;
    f >> s;
    vector<ll> blocks;
    vector<pair<ll, ll>> files, gaps;
    for (size_t i = 0; i < s.size(); i++) {
        ll n = s[i] - '0', v = -1;
        if (i % 2 == 0) { files.push_back({(ll)blocks.size(), n}); v = i / 2; }
        else gaps.push_back({(ll)blocks.size(), n});
        for (ll k = 0; k < n; k++) blocks.push_back(v);
    }
    auto b = blocks;
    size_t i = 0, j = b.size() - 1;
    for (;;) {
        while (i < j && b[i] != -1) i++;
        while (i < j && b[j] == -1) j--;
        if (i >= j) break;
        b[i] = b[j]; b[j] = -1;
    }
    ll p1 = 0, p2 = 0;
    for (size_t k = 0; k < b.size(); k++) if (b[k] >= 0) p1 += k * b[k];
    printf("%lld\n", p1);
    for (ll fid = files.size() - 1; fid >= 0; fid--) {
        auto [pos, n] = files[fid];
        for (auto& g : gaps) {
            if (g.first >= pos) break;
            if (g.second >= n) { pos = g.first; g.first += n; g.second -= n; break; }
        }
        p2 += fid * (pos * n + n * (n - 1) / 2);
    }
    printf("%lld\n", p2);
}
