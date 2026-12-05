// N-body: simulate 1000 steps for energy; axes are independent, so part 2 = LCM of per-axis cycle lengths.
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <numeric>
#include <regex>
#include <string>
#include <vector>
using namespace std;
typedef vector<long long> V;

static void step(V& p, V& v) {
    size_t n = p.size();
    for (size_t i = 0; i < n; i++)
        for (size_t j = 0; j < n; j++) v[i] += (p[j] > p[i]) - (p[j] < p[i]);
    for (size_t i = 0; i < n; i++) p[i] += v[i];
}

static unsigned long long period(const V& a) {
    V p = a, v(a.size(), 0);
    for (unsigned long long n = 1;; n++) {
        step(p, v);
        bool same = p == a;
        for (long long x : v) same = same && x == 0;
        if (same) return n;
    }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<V> axes(3);
    string line;
    regex re("-?\\d+");
    while (getline(in, line)) {
        vector<long long> nums;
        for (sregex_iterator it(line.begin(), line.end(), re), e; it != e; ++it) nums.push_back(stoll(it->str()));
        if (nums.size() < 3) continue;
        for (int a = 0; a < 3; a++) axes[a].push_back(nums[a]);
    }
    vector<V> ps = axes, vs;
    for (auto& a : axes) vs.push_back(V(a.size(), 0));
    for (int s = 0; s < 1000; s++)
        for (int a = 0; a < 3; a++) step(ps[a], vs[a]);
    long long total = 0;
    for (size_t i = 0; i < ps[0].size(); i++) {
        long long pot = 0, kin = 0;
        for (int a = 0; a < 3; a++) { pot += llabs(ps[a][i]); kin += llabs(vs[a][i]); }
        total += pot * kin;
    }
    printf("%lld\n", total);
    unsigned long long l = 1;
    for (auto& a : axes) l = lcm(l, period(a));
    printf("%llu\n", l);
}
