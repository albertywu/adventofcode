// Part 1: simulate 2000 steps. Part 2: per buyer, record the price at the first occurrence of each 4-change window; sum and take max.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

ll step(ll x) {
    const ll mask = (1 << 24) - 1;
    x = ((x << 6) ^ x) & mask;
    x = (x >> 5) ^ x;
    return ((x << 11) ^ x) & mask;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    const int SIZE = 19 * 19 * 19 * 19;
    vector<ll> sums(SIZE, 0);
    ll total = 0, x;
    while (f >> x) {
        ll prev = x % 10;
        int key = 0;
        vector<char> seen(SIZE, 0);
        for (int i = 1; i <= 2000; i++) {
            x = step(x);
            ll p = x % 10;
            key = (key * 19 + (p - prev + 9)) % SIZE;
            prev = p;
            if (i >= 4 && !seen[key]) { seen[key] = 1; sums[key] += p; }
        }
        total += x;
    }
    printf("%lld\n%lld\n", total, *max_element(sums.begin(), sums.end()));
}
