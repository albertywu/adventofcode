// Day 7: DFS over left-to-right operator choices (+, *, and || for part 2), pruning once the value exceeds the target.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
bool ok(ll t, const vector<ll>& n, size_t i, ll cur, bool cat) {
    if (cur > t) return false;
    if (i == n.size()) return cur == t;
    if (ok(t, n, i + 1, cur + n[i], cat) || ok(t, n, i + 1, cur * n[i], cat)) return true;
    if (cat) {
        ll m = 1;
        while (m <= n[i]) m *= 10;
        return ok(t, n, i + 1, cur * m + n[i], cat);
    }
    return false;
}
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string l;
    ll p1 = 0, p2 = 0;
    while (getline(f, l)) {
        if (l.empty()) continue;
        ll t;
        char c;
        istringstream ss(l);
        ss >> t >> c;
        vector<ll> n;
        ll x;
        while (ss >> x) n.push_back(x);
        if (ok(t, n, 1, n[0], false)) p1 += t;
        if (ok(t, n, 1, n[0], true)) p2 += t;
    }
    printf("%lld\n%lld\n", p1, p2);
}
