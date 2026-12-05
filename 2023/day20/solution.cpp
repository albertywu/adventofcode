// Day 20: simulate pulses. Part 2: rx is fed by one conjunction; each of its inputs goes high on a fixed cycle, so answer = LCM of those first-high press counts.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

map<string, vector<string>> mods, inputs;
map<string, char> kind;

pair<array<ll, 2>, map<string, ll>> run(int presses, const set<string>& watch) {
    map<string, bool> state;
    map<string, map<string, bool>> mem;
    for (auto& [n, t] : kind)
        if (t == '&') for (auto& i : inputs[n]) mem[n][i] = false;
    array<ll, 2> counts{0, 0};
    map<string, ll> first;
    for (int press = 1; press <= presses; press++) {
        deque<tuple<string, string, bool>> q;
        q.push_back({"button", "broadcaster", false});
        while (!q.empty()) {
            auto [src, dst, high] = q.front();
            q.pop_front();
            counts[high]++;
            if (high && watch.count(src) && !first.count(src)) first[src] = press;
            bool out;
            auto it = kind.find(dst);
            if (it == kind.end()) continue;
            if (it->second == 'b') out = high;
            else if (it->second == '%') {
                if (high) continue;
                state[dst] = !state[dst];
                out = state[dst];
            } else {
                mem[dst][src] = high;
                out = false;
                for (auto& [k, v] : mem[dst]) if (!v) out = true;
            }
            for (auto& o : mods[dst]) q.push_back({dst, o, out});
        }
    }
    return {counts, first};
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) {
        if (line.empty()) continue;
        size_t arrow = line.find(" -> ");
        string name = line.substr(0, arrow), outs = line.substr(arrow + 4);
        char t = 'b';
        if (name[0] == '%' || name[0] == '&') { t = name[0]; name = name.substr(1); }
        stringstream ss(outs);
        string o;
        while (getline(ss, o, ',')) { if (o[0] == ' ') o = o.substr(1); mods[name].push_back(o); }
        kind[name] = t;
    }
    for (auto& [n, outs] : mods) for (auto& o : outs) inputs[o].push_back(n);
    auto c = run(1000, {}).first;
    printf("%lld\n", c[0] * c[1]);
    set<string> watch(inputs[inputs["rx"][0]].begin(), inputs[inputs["rx"][0]].end());
    auto first = run(100000, watch).second;
    ll l = 1;
    for (auto& [k, v] : first) l = l / __gcd(l, v) * v;
    printf("%lld\n", l);
}
