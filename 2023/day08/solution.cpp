// Day 8: follow L/R instructions through a node graph. Part 2: each ghost's cycle length to a Z node; answer = LCM.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

string ins;
map<string, pair<string, string>> g;

ll steps(string node, function<bool(const string&)> done) {
    ll n = 0;
    while (!done(node)) {
        auto& [l, r] = g[node];
        node = ins[n % ins.size()] == 'L' ? l : r;
        n++;
    }
    return n;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    getline(in, ins);
    while (getline(in, line)) {
        if (line.size() < 15) continue;
        g[line.substr(0, 3)] = {line.substr(7, 3), line.substr(12, 3)};
    }
    auto endsWith = [](const string& s, char c) { return s.back() == c; };
    ll p1 = g.count("AAA") ? steps("AAA", [](const string& s) { return s == "ZZZ"; }) : 0;
    ll l = 1;
    for (auto& [k, v] : g)
        if (endsWith(k, 'A')) l = lcm(l, steps(k, [&](const string& s) { return endsWith(s, 'Z'); }));
    printf("%lld\n%lld\n", p1, l);
}
