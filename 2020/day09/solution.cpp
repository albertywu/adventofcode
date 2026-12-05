// Day 9: part 1 first number that is not a sum of two of the previous 25; part 2 contiguous run summing to it (sliding window).
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<long long> n;
    long long v;
    while (in >> v) n.push_back(v);
    const int W = 25;
    auto ok = [&](int i) {
        for (int a = i - W; a < i; a++)
            for (int b = a + 1; b < i; b++)
                if (n[a] != n[b] && n[a] + n[b] == n[i]) return true;
        return false;
    };
    long long t = 0;
    for (int i = W; i < (int)n.size(); i++)
        if (!ok(i)) { t = n[i]; break; }
    printf("%lld\n", t);
    long long s = 0;
    size_t lo = 0;
    for (size_t hi = 0; hi < n.size(); hi++) {
        s += n[hi];
        while (s > t) s -= n[lo++];
        if (s == t && hi > lo) {
            auto [mn, mx] = minmax_element(n.begin() + lo, n.begin() + hi + 1);
            printf("%lld\n", *mn + *mx);
            break;
        }
    }
}
