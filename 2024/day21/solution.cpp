// Per keypad move, try horizontal-first and vertical-first (skipping the gap); memoised cost over N directional layers.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
typedef map<char, pair<int, int>> Pad;

Pad mk(vector<string> rows) {
    Pad m;
    for (int r = 0; r < (int)rows.size(); r++)
        for (int i = 0; i < (int)rows[r].size(); i++) m[rows[r][i]] = {r, i};
    return m;
}
Pad NUM = mk({"789", "456", "123", " 0A"}), DIR = mk({" ^A", "<v>"});

vector<string> moves(Pad& pad, char a, char b) {
    auto [r1, c1] = pad[a];
    auto [r2, c2] = pad[b];
    auto [gr, gc] = pad[' '];
    string v(abs(r2 - r1), r2 > r1 ? 'v' : '^'), h(abs(c2 - c1), c2 > c1 ? '>' : '<');
    vector<string> out;
    if (!(r1 == gr && c2 == gc)) out.push_back(h + v + "A");
    if (!(r2 == gr && c1 == gc) && !v.empty() && !h.empty()) out.push_back(v + h + "A");
    return out;
}

map<pair<string, int>, ll> memo;
ll cost(const string& seq, int depth) {
    if (depth == 0) return seq.size();
    auto k = make_pair(seq, depth);
    auto it = memo.find(k);
    if (it != memo.end()) return it->second;
    string s = "A" + seq;
    ll t = 0;
    for (size_t i = 0; i < seq.size(); i++) {
        ll best = LLONG_MAX;
        for (auto& m : moves(DIR, s[i], s[i + 1])) best = min(best, cost(m, depth - 1));
        t += best;
    }
    return memo[k] = t;
}

ll solve(vector<string>& codes, int robots) {
    ll total = 0;
    for (auto& code : codes) {
        string s = "A" + code;
        ll n = 0;
        for (size_t i = 0; i < code.size(); i++) {
            ll best = LLONG_MAX;
            for (auto& m : moves(NUM, s[i], s[i + 1])) best = min(best, cost(m, robots));
            n += best;
        }
        total += n * stoll(code.substr(0, code.size() - 1));
    }
    return total;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<string> codes;
    string c;
    while (f >> c) codes.push_back(c);
    printf("%lld\n%lld\n", solve(codes, 2), solve(codes, 25));
}
