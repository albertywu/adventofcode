// Day 19: part 1 runs each part through the workflows; part 2 pushes (x,m,a,s) value ranges through, splitting at each rule.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

struct Rule { int cat; bool less; int val; string dest; };  // cat -1 = unconditional
map<string, vector<Rule>> flows;

int catIndex(char c) { return string("xmas").find(c); }

bool accepted(const array<int, 4>& part) {
    string cur = "in";
    while (cur != "A" && cur != "R") {
        for (auto& r : flows[cur]) {
            if (r.cat < 0 || (r.less ? part[r.cat] < r.val : part[r.cat] > r.val)) { cur = r.dest; break; }
        }
    }
    return cur == "A";
}

ll countRanges(const string& cur, array<pair<int, int>, 4> rg) {
    if (cur == "R") return 0;
    if (cur == "A") {
        ll n = 1;
        for (auto& r : rg) n *= r.second - r.first + 1;
        return n;
    }
    ll n = 0;
    for (auto& r : flows[cur]) {
        if (r.cat < 0) return n + countRanges(r.dest, rg);
        auto [lo, hi] = rg[r.cat];
        pair<int, int> yes, no;
        if (r.less) { yes = {lo, min(hi, r.val - 1)}; no = {max(lo, r.val), hi}; }
        else { yes = {max(lo, r.val + 1), hi}; no = {lo, min(hi, r.val)}; }
        if (yes.first <= yes.second) { auto nr = rg; nr[r.cat] = yes; n += countRanges(r.dest, nr); }
        if (no.first > no.second) return n;
        rg[r.cat] = no;
    }
    return n;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line) && !line.empty()) {
        size_t b = line.find('{');
        string name = line.substr(0, b), body = line.substr(b + 1, line.size() - b - 2);
        stringstream ss(body);
        string r;
        vector<Rule> rules;
        while (getline(ss, r, ',')) {
            size_t colon = r.find(':');
            if (colon == string::npos) rules.push_back({-1, false, 0, r});
            else rules.push_back({catIndex(r[0]), r[1] == '<', stoi(r.substr(2, colon - 2)), r.substr(colon + 1)});
        }
        flows[name] = rules;
    }
    ll total = 0;
    while (getline(in, line)) {
        if (line.empty()) continue;
        array<int, 4> part{};
        stringstream ss(line.substr(1, line.size() - 2));
        string kv;
        while (getline(ss, kv, ',')) part[catIndex(kv[0])] = stoi(kv.substr(2));
        if (accepted(part)) total += part[0] + part[1] + part[2] + part[3];
    }
    array<pair<int, int>, 4> full;
    full.fill({1, 4000});
    printf("%lld\n%lld\n", total, countRanges("in", full));
}
