// Day 5: push seed intervals through each mapping stage, splitting intervals at mapping-range boundaries.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
typedef pair<ll, ll> Iv;

ll solve(vector<Iv> intervals, const vector<vector<array<ll, 3>>>& maps) {
    for (auto& m : maps) {
        vector<Iv> out, todo = intervals;
        for (auto& [dst, src, n] : m) {
            vector<Iv> rest;
            for (auto& [lo, hi] : todo) {
                ll a = max(lo, src), b = min(hi, src + n);
                if (a < b) out.push_back({a - src + dst, b - src + dst});
                if (lo < min(hi, src)) rest.push_back({lo, min(hi, src)});
                if (max(lo, src + n) < hi) rest.push_back({max(lo, src + n), hi});
            }
            todo = rest;
        }
        out.insert(out.end(), todo.begin(), todo.end());  // uncovered parts map to themselves
        intervals = out;
    }
    ll best = LLONG_MAX;
    for (auto& x : intervals) best = min(best, x.first);
    return best;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    getline(in, line);
    istringstream ss(line.substr(line.find(':') + 1));
    vector<ll> seeds;
    ll x;
    while (ss >> x) seeds.push_back(x);
    vector<vector<array<ll, 3>>> maps;
    while (getline(in, line)) {
        if (line.empty()) continue;
        if (!isdigit(line[0])) { maps.emplace_back(); continue; }
        istringstream ls(line);
        array<ll, 3> r;
        ls >> r[0] >> r[1] >> r[2];
        maps.back().push_back(r);
    }
    vector<Iv> s1, s2;
    for (ll s : seeds) s1.push_back({s, s + 1});
    for (size_t i = 0; i + 1 < seeds.size(); i += 2) s2.push_back({seeds[i], seeds[i] + seeds[i + 1]});
    printf("%lld\n%lld\n", solve(s1, maps), solve(s2, maps));
}
