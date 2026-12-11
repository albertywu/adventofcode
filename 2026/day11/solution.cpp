// Every instruction maps acc -> sign*acc + offset, optionally only when acc < Y or acc > Y.
// Part 1: run the program on 2026.
// Part 2: count every start value that ends at 2026. Work backwards from the set {2026},
// kept as sorted, merged integer intervals: the values an instruction sends into S are the
// condition-true values whose image lands in S, plus the condition-false values already in
// S. Each step is a bijection or an intersection, so the intervals stay finite.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <optional>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

using namespace std;
using ll = long long;
using Iv = pair<ll, ll>;

const ll ITEM = 2026;

struct Ins {
    ll sign, off;
    char op;  // 0, '<' or '>'
    ll y;
    bool applies(ll acc) const { return op == 0 || (op == '<' && acc < y) || (op == '>' && acc > y); }
    // [lo, hi] intersected with the values where the condition is `want`.
    optional<Iv> clip(ll lo, ll hi, bool want) const {
        if (op == 0) return want ? optional<Iv>(Iv{lo, hi}) : nullopt;
        if ((op == '<') == want) hi = min(hi, op == '<' ? y - 1 : y);
        else lo = max(lo, op == '>' ? y + 1 : y);
        return lo <= hi ? optional<Iv>(Iv{lo, hi}) : nullopt;
    }
};

vector<Ins> parse(const string& path) {
    ifstream in(path);
    if (!in) throw runtime_error("cannot read " + path);
    vector<Ins> prog;
    string line;
    while (getline(in, line)) {
        istringstream ss(line);
        vector<string> w;
        string t;
        while (ss >> t) w.push_back(t);
        if (w.empty()) continue;
        // "acc = acc + X [if acc < Y]" or "acc = X - acc [if acc > Y]"
        Ins ins{};
        if (w[2] == "acc") ins = {1, stoll(w[4]), 0, 0};
        else ins = {-1, stoll(w[2]), 0, 0};
        if (w.size() == 9) {
            ins.op = w[7][0];
            ins.y = stoll(w[8]);
        } else if (w.size() != 5) {
            throw runtime_error("bad line: " + line);
        }
        prog.push_back(ins);
    }
    return prog;
}

ll run(const vector<Ins>& prog, ll acc) {
    for (auto& ins : prog)
        if (ins.applies(acc)) acc = ins.sign * acc + ins.off;
    return acc;
}

vector<Iv> merge(vector<Iv> ivs) {
    sort(ivs.begin(), ivs.end());
    vector<Iv> out;
    for (auto [lo, hi] : ivs) {
        if (!out.empty() && lo <= out.back().second + 1) out.back().second = max(out.back().second, hi);
        else out.push_back({lo, hi});
    }
    return out;
}

vector<Iv> preimages(const vector<Ins>& prog, ll target) {
    vector<Iv> s{{target, target}};
    for (auto it = prog.rbegin(); it != prog.rend(); ++it) {
        vector<Iv> nxt;
        for (auto [lo, hi] : s) {
            ll a = (lo - it->off) * it->sign, b = (hi - it->off) * it->sign;  // values mapped into [lo, hi]
            if (auto p = it->clip(min(a, b), max(a, b), true)) nxt.push_back(*p);
            if (auto p = it->clip(lo, hi, false)) nxt.push_back(*p);
        }
        s = merge(nxt);
    }
    return s;
}

int main(int argc, char** argv) {
    auto prog = parse(argc > 1 ? argv[1] : "input.txt");
    cout << run(prog, ITEM) << "\n";
    ll total = 0;
    for (auto [lo, hi] : preimages(prog, ITEM)) total += hi - lo + 1;
    cout << total << "\n";
}
