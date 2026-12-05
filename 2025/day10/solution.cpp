// Part 1: min XOR-subset of buttons. Part 2: parity halving: f(t) = min over button subsets S whose
// effect matches t mod 2 (and <= t) of |S| + 2*f((t - effect(S)) / 2), memoized.
#include <bits/stdc++.h>
using namespace std;
typedef vector<int> V;
const long long INF = 1000000000;

static V nums(const string& s) {
    V r; stringstream ss(s); string p;
    while (getline(ss, p, ',')) r.push_back(stoi(p));
    return r;
}

static long long solve1(const string& diag, const vector<V>& btns) {
    unsigned target = 0;
    for (size_t i = 0; i < diag.size(); i++) if (diag[i] == '#') target |= 1u << i;
    vector<unsigned> masks;
    for (auto& b : btns) { unsigned m = 0; for (int x : b) m |= 1u << x; masks.push_back(m); }
    long long best = INF;
    for (unsigned m = 0; m < (1u << masks.size()); m++) {
        unsigned v = 0;
        for (size_t i = 0; i < masks.size(); i++) if (m >> i & 1) v ^= masks[i];
        if (v == target) best = min(best, (long long)__builtin_popcount(m));
    }
    return best;
}

static map<V, vector<pair<int, V>>> by;
static map<V, long long> memo;

static long long f(const V& t) {
    bool zero = true;
    for (int x : t) if (x) zero = false;
    if (zero) return 0;
    auto it = memo.find(t);
    if (it != memo.end()) return it->second;
    V key(t.size());
    for (size_t i = 0; i < t.size(); i++) key[i] = t[i] & 1;
    long long best = INF;
    auto bi = by.find(key);
    if (bi != by.end()) {
        for (auto& [cnt, eff] : bi->second) {
            bool ok = true; V r(t.size());
            for (size_t i = 0; i < t.size(); i++) {
                if (eff[i] > t[i]) { ok = false; break; }
                r[i] = (t[i] - eff[i]) / 2;
            }
            if (!ok) continue;
            long long v = f(r);
            if (v < INF) best = min(best, cnt + 2 * v);
        }
    }
    memo[t] = best;
    return best;
}

static long long solve2(const vector<V>& btns, const V& goal) {
    by.clear(); memo.clear();
    size_t n = goal.size();
    for (unsigned m = 0; m < (1u << btns.size()); m++) {
        V eff(n, 0); int cnt = 0;
        for (size_t i = 0; i < btns.size(); i++)
            if (m >> i & 1) { cnt++; for (int x : btns[i]) eff[x]++; }
        V key(n);
        for (size_t i = 0; i < n; i++) key[i] = eff[i] & 1;
        by[key].push_back({cnt, eff});
    }
    return f(goal);
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line; long long p1 = 0, p2 = 0;
    while (getline(in, line)) {
        if (line.find('[') == string::npos) continue;
        string diag = line.substr(line.find('[') + 1, line.find(']') - line.find('[') - 1);
        vector<V> btns;
        size_t pos = 0;
        while ((pos = line.find('(', pos)) != string::npos) {
            size_t e = line.find(')', pos);
            btns.push_back(nums(line.substr(pos + 1, e - pos - 1)));
            pos = e;
        }
        size_t s = line.find('{'), e = line.find('}');
        V goal = nums(line.substr(s + 1, e - s - 1));
        p1 += solve1(diag, btns);
        p2 += solve2(btns, goal);
    }
    printf("%lld\n%lld\n", p1, p2);
}
