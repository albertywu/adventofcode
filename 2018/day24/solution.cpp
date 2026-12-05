// Simulate the fight (target selection by power/initiative, attacks by initiative).
// Part 2: scan boosts upward (outcome is non-monotonic); stalemates count as losses.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

struct Group {
    int side;
    ll n, hp, dmg, ini;
    vector<string> weak, imm;
    string typ;
};

static bool has(const vector<string>& v, const string& s) { return find(v.begin(), v.end(), s) != v.end(); }

static ll damage(const Group& a, const Group& d) {
    if (has(d.imm, a.typ)) return 0;
    ll p = a.n * a.dmg;
    return has(d.weak, a.typ) ? p * 2 : p;
}

static vector<string> split(const string& s, const string& sep) {
    vector<string> out;
    size_t i = 0, j;
    while ((j = s.find(sep, i)) != string::npos) { out.push_back(s.substr(i, j - i)); i = j + sep.size(); }
    out.push_back(s.substr(i));
    return out;
}

static Group parse_group(const string& line, int side) {
    istringstream is(line);
    vector<string> t;
    string w;
    while (is >> w) t.push_back(w);
    size_t l = t.size();
    Group g;
    g.side = side;
    g.n = stoll(t[0]);
    g.hp = stoll(t[4]);
    g.dmg = stoll(t[l - 6]);
    g.typ = t[l - 5];
    g.ini = stoll(t[l - 1]);
    size_t s = line.find('('), e = line.find(')');
    if (s != string::npos && e != string::npos) {
        for (auto& part : split(line.substr(s + 1, e - s - 1), "; ")) {
            if (part.rfind("weak to ", 0) == 0) g.weak = split(part.substr(8), ", ");
            else if (part.rfind("immune to ", 0) == 0) g.imm = split(part.substr(10), ", ");
        }
    }
    return g;
}

static pair<int, ll> fight(const vector<Group>& groups, ll boost) {
    vector<Group> gs = groups;
    for (auto& g : gs) if (g.side == 0) g.dmg += boost;
    for (;;) {
        gs.erase(remove_if(gs.begin(), gs.end(), [](const Group& g) { return g.n <= 0; }), gs.end());
        bool one = true;
        for (auto& g : gs) if (g.side != gs[0].side) one = false;
        if (one) break;
        int m = gs.size();
        vector<int> order(m);
        iota(order.begin(), order.end(), 0);
        sort(order.begin(), order.end(), [&](int a, int b) {
            ll pa = gs[a].n * gs[a].dmg, pb = gs[b].n * gs[b].dmg;
            return pa != pb ? pa > pb : gs[a].ini > gs[b].ini;
        });
        vector<bool> taken(m, false);
        vector<int> target(m, -1);
        for (int a : order) {
            int best = -1;
            tuple<ll, ll, ll> bk;
            for (int d = 0; d < m; d++) {
                if (gs[d].side == gs[a].side || taken[d]) continue;
                ll dm = damage(gs[a], gs[d]);
                if (dm == 0) continue;
                tuple<ll, ll, ll> k{dm, gs[d].n * gs[d].dmg, gs[d].ini};
                if (best < 0 || k > bk) { best = d; bk = k; }
            }
            if (best >= 0) { taken[best] = true; target[a] = best; }
        }
        vector<int> att(m);
        iota(att.begin(), att.end(), 0);
        sort(att.begin(), att.end(), [&](int a, int b) { return gs[a].ini > gs[b].ini; });
        ll killed = 0;
        for (int a : att) {
            if (gs[a].n <= 0 || target[a] < 0) continue;
            Group& d = gs[target[a]];
            ll k = min(d.n, damage(gs[a], d) / d.hp);
            d.n -= k;
            killed += k;
        }
        if (killed == 0) return {-1, 0};
    }
    ll total = 0;
    for (auto& g : gs) total += g.n;
    return {gs[0].side, total};
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<Group> groups;
    string line;
    int side = 0;
    while (getline(in, line)) {
        while (!line.empty() && isspace((unsigned char)line.back())) line.pop_back();
        if (line.rfind("Immune", 0) == 0) side = 0;
        else if (line.rfind("Infection", 0) == 0) side = 1;
        else if (!line.empty()) groups.push_back(parse_group(line, side));
    }
    printf("%lld\n", fight(groups, 0).second);
    for (ll boost = 1;; boost++) {
        auto [w, u] = fight(groups, boost);
        if (w == 0) { printf("%lld\n", u); break; }
    }
}
