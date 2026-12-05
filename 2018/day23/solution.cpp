// Part 1: count bots within strongest bot's radius. Part 2: best-first octree subdivision keyed by
// (-bots in range, min distance to origin, size); the first unit cell popped is optimal.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
typedef tuple<ll, ll, ll, ll, ll, ll> Cell;

static ll gap(ll lo, ll hi, ll v) { return v < lo ? lo - v : v > hi ? v - hi : 0; }

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<array<ll, 4>> bots;
    string line;
    while (getline(in, line)) {
        vector<ll> v;
        for (size_t i = 0; i < line.size();) {
            if (isdigit(line[i]) || (line[i] == '-' && i + 1 < line.size() && isdigit(line[i + 1]))) {
                size_t j = i + 1;
                while (j < line.size() && isdigit(line[j])) j++;
                v.push_back(stoll(line.substr(i, j - i)));
                i = j;
            } else i++;
        }
        if (v.size() >= 4) bots.push_back({v[0], v[1], v[2], v[3]});
    }
    auto st = *max_element(bots.begin(), bots.end(), [](auto& a, auto& b) { return a[3] < b[3]; });
    int p1 = 0;
    for (auto& b : bots)
        if (llabs(b[0] - st[0]) + llabs(b[1] - st[1]) + llabs(b[2] - st[2]) <= st[3]) p1++;
    auto count = [&](ll x, ll y, ll z, ll s) {
        ll n = 0;
        for (auto& b : bots)
            if (gap(x, x + s - 1, b[0]) + gap(y, y + s - 1, b[1]) + gap(z, z + s - 1, b[2]) <= b[3]) n++;
        return n;
    };
    auto mind = [&](ll x, ll y, ll z, ll s) {
        return gap(x, x + s - 1, 0) + gap(y, y + s - 1, 0) + gap(z, z + s - 1, 0);
    };
    ll ext = 0;
    for (auto& b : bots)
        for (int k = 0; k < 3; k++) ext = max(ext, llabs(b[k]) + b[3]);
    ll size = 1;
    while (size <= 2 * ext) size *= 2;
    ll o = -size / 2;
    priority_queue<Cell, vector<Cell>, greater<Cell>> pq;
    pq.push({-count(o, o, o, size), mind(o, o, o, size), size, o, o, o});
    ll p2 = 0;
    while (!pq.empty()) {
        auto [nc, d, s, x, y, z] = pq.top();
        pq.pop();
        if (s == 1) { p2 = d; break; }
        ll h = s / 2;
        for (ll dx : {0LL, h}) for (ll dy : {0LL, h}) for (ll dz : {0LL, h}) {
            ll cx = x + dx, cy = y + dy, cz = z + dz;
            pq.push({-count(cx, cy, cz, h), mind(cx, cy, cz, h), h, cx, cy, cz});
        }
    }
    printf("%d\n%lld\n", p1, p2);
}
