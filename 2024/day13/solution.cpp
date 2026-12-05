// Each machine is a 2x2 linear system solved with Cramer's rule; keep non-negative integer solutions.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

ll cost(array<ll, 6> m, ll limit) {
    auto [ax, ay, bx, by, px, py] = m;
    ll det = ax * by - ay * bx;
    if (det == 0) return 0;
    ll n1 = px * by - py * bx, n2 = ax * py - ay * px;
    if (n1 % det || n2 % det) return 0;
    ll na = n1 / det, nb = n2 / det;
    if (na < 0 || nb < 0 || (limit > 0 && (na > limit || nb > limit))) return 0;
    return 3 * na + nb;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string text((istreambuf_iterator<char>(f)), istreambuf_iterator<char>());
    vector<ll> nums;
    for (size_t i = 0; i < text.size();) {
        if (isdigit(text[i])) { ll n = 0; while (i < text.size() && isdigit(text[i])) n = n * 10 + (text[i++] - '0'); nums.push_back(n); }
        else i++;
    }
    const ll off = 10000000000000LL;
    ll p1 = 0, p2 = 0;
    for (size_t i = 0; i + 6 <= nums.size(); i += 6) {
        array<ll, 6> m;
        for (int k = 0; k < 6; k++) m[k] = nums[i + k];
        p1 += cost(m, 100);
        m[4] += off; m[5] += off;
        p2 += cost(m, 0);
    }
    printf("%lld\n%lld\n", p1, p2);
}
