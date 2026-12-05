// Day 15: part 1 merges per-sensor intervals on one row; part 2 intersects the diagonals just outside each sensor's
// diamond (the lone gap must lie on such a crossing) and tests candidates against every sensor.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

struct Sensor { ll sx, sy, bx, by, r; };

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<Sensor> S;
    string line;
    ll big = 0;
    while (getline(f, line)) {
        vector<ll> v;
        for (size_t i = 0; i < line.size(); i++)
            if (isdigit(line[i])) {
                bool neg = i > 0 && line[i - 1] == '-';
                ll n = 0;
                while (i < line.size() && isdigit(line[i])) n = n * 10 + (line[i++] - '0');
                v.push_back(neg ? -n : n);
            }
        if (v.size() < 4) continue;
        for (int i = 0; i < 4; i++) big = max(big, llabs(v[i]));
        S.push_back({v[0], v[1], v[2], v[3], llabs(v[0] - v[2]) + llabs(v[1] - v[3])});
    }
    ll ROW = 2000000, LIM = 4000000;
    if (big <= 100) ROW = 10, LIM = 20;

    vector<pair<ll, ll>> iv;
    for (auto& s : S) {
        ll w = s.r - llabs(s.sy - ROW);
        if (w >= 0) iv.push_back({s.sx - w, s.sx + w});
    }
    sort(iv.begin(), iv.end());
    ll covered = 0, hi = 0;
    bool started = false;
    for (auto [a, b] : iv) {
        if (!started || a > hi) { covered += b - a + 1; hi = b; started = true; }
        else if (b > hi) { covered += b - hi; hi = b; }
    }
    set<ll> beacons;
    for (auto& s : S) if (s.by == ROW) beacons.insert(s.bx);
    printf("%lld\n", covered - (ll)beacons.size());

    set<ll> asc, desc;
    for (auto& s : S)
        for (ll d : {s.r + 1, -s.r - 1}) {
            asc.insert(s.sy - s.sx + d);
            desc.insert(s.sy + s.sx + d);
        }
    for (ll a : asc)
        for (ll b : desc) {
            if ((a + b) % 2) continue;
            ll x = (b - a) / 2, y = (a + b) / 2;
            if (x < 0 || x > LIM || y < 0 || y > LIM) continue;
            bool ok = true;
            for (auto& s : S)
                if (llabs(x - s.sx) + llabs(y - s.sy) <= s.r) { ok = false; break; }
            if (ok) { printf("%lld\n", x * 4000000 + y); return 0; }
        }
}
