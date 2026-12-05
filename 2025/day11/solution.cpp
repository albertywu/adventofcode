// Count paths in a DAG with memoization; part 2 multiplies segment counts through fft and dac (either order).
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
map<string, vector<string>> g;
map<pair<string, string>, ll> memo;

ll paths(const string& a, const string& b) {
    if (a == b) return 1;
    auto k = make_pair(a, b);
    auto it = memo.find(k);
    if (it != memo.end()) return it->second;
    ll s = 0;
    for (auto& c : g[a]) s += paths(c, b);
    memo[k] = s;
    return s;
}
ll via(const string& a, const string& b, const string& c, const string& d) {
    return paths(a, b) * paths(b, c) * paths(c, d);
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l;
    while (getline(in, l)) {
        size_t p = l.find(':');
        if (p == string::npos) continue;
        stringstream ss(l.substr(p + 1)); string t;
        vector<string> outs;
        while (ss >> t) outs.push_back(t);
        g[l.substr(0, p)] = outs;
    }
    printf("%lld\n", paths("you", "out"));
    printf("%lld\n", via("svr", "fft", "dac", "out") + via("svr", "dac", "fft", "out"));
}
