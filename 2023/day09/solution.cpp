// Day 9: extrapolate with repeated differences; next value = sum of last elements, previous = same on reversed row.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

ll extrap(const vector<ll>& v) {
    if (all_of(v.begin(), v.end(), [](ll x) { return x == 0; })) return 0;
    vector<ll> d;
    for (size_t i = 1; i < v.size(); i++) d.push_back(v[i] - v[i - 1]);
    return v.back() + extrap(d);
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    ll p1 = 0, p2 = 0;
    while (getline(in, line)) {
        if (line.empty()) continue;
        istringstream ss(line);
        vector<ll> r;
        ll x;
        while (ss >> x) r.push_back(x);
        p1 += extrap(r);
        reverse(r.begin(), r.end());
        p2 += extrap(r);
    }
    printf("%lld\n%lld\n", p1, p2);
}
