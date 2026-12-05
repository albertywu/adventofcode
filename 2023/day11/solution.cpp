// Day 11: sum of pairwise Manhattan distances after expanding empty rows/cols.
// Expand each coordinate, then sum pair distances per axis via sorted prefix sums.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <set>
#include <string>
#include <vector>
using namespace std;
typedef long long ll;

vector<pair<ll, ll>> gal;

ll solve(ll factor) {
    ll sum = 0;
    for (int idx = 0; idx < 2; idx++) {
        auto get = [&](const pair<ll, ll>& g) { return idx == 0 ? g.first : g.second; };
        set<ll> occ;
        for (auto& g : gal) occ.insert(get(g));
        vector<ll> out;
        for (auto& g : gal) {
            ll v = get(g), empty = 0;
            for (ll k = 0; k < v; k++) if (!occ.count(k)) empty++;
            out.push_back(v + empty * (factor - 1));
        }
        sort(out.begin(), out.end());
        ll prefix = 0;
        for (size_t i = 0; i < out.size(); i++) {
            sum += out[i] * (ll)i - prefix;
            prefix += out[i];
        }
    }
    return sum;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string l;
    for (ll r = 0; getline(f, l); r++)
        for (ll c = 0; c < (ll)l.size(); c++)
            if (l[c] == '#') gal.push_back({r, c});
    cout << solve(2) << "\n" << solve(1000000) << "\n";
}
