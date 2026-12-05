// Sieve: each elf adds presents to its multiples; find first house reaching target.
#include <bits/stdc++.h>
using namespace std;
long long t;
long long solve(long long per, long long limit) {
    long long n = t / per + 1;
    vector<long long> h(n + 1, 0);
    for (long long e = 1; e <= n; e++) {
        long long end = limit > 0 ? min(n, e * limit) : n;
        for (long long k = e; k <= end; k += e) h[k] += e * per;
    }
    for (long long i = 1; i <= n; i++) if (h[i] >= t) return i;
    return -1;
}
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    f >> t;
    cout << solve(10, 0) << "\n" << solve(11, 50) << "\n";
}
