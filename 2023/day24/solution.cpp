// Day 24: part 1 intersects 2D paths with exact __int128 cross products. Part 2: cross-product equations of 3 hailstones are linear in (p, v);
// solve the 6x6 system by Gaussian elimination modulo the prime 2**61-1 (the true solution is a small integer, so it is recovered exactly).
#include <bits/stdc++.h>
using namespace std;
typedef __int128 i128;
typedef unsigned __int128 u128;
typedef array<i128, 3> Vec3;

const u128 M = ((u128)1 << 61) - 1;
u128 mulmod(u128 a, u128 b) { return a * b % M; }
u128 powmod(u128 b, u128 e) {
    u128 r = 1;
    for (; e > 0; e >>= 1) { if (e & 1) r = mulmod(r, b); b = mulmod(b, b); }
    return r;
}
u128 tomod(i128 x) { i128 r = x % (i128)M; if (r < 0) r += M; return (u128)r; }
Vec3 cross(Vec3 a, Vec3 b) { return {a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0]}; }
Vec3 sub(Vec3 a, Vec3 b) { return {a[0] - b[0], a[1] - b[1], a[2] - b[2]}; }

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<pair<Vec3, Vec3>> stones;
    long long a, b, c, d, e, f;
    char ch;
    while (in >> a >> ch >> b >> ch >> c >> ch >> d >> ch >> e >> ch >> f)
        stones.push_back({{a, b, c}, {d, e, f}});
    // note: the '@' is consumed by the first `ch` between c and d
    const i128 lo = 200000000000000LL, hi = 400000000000000LL;
    int count = 0;
    int n = stones.size();
    for (int i = 0; i < n; i++) {
        auto [p, v] = stones[i];
        for (int j = i + 1; j < n; j++) {
            auto [q, w] = stones[j];
            i128 den = v[0] * w[1] - v[1] * w[0];
            if (den == 0) continue;
            i128 dx = q[0] - p[0], dy = q[1] - p[1];
            i128 tn = dx * w[1] - dy * w[0], sn = dx * v[1] - dy * v[0];
            if (den < 0) { den = -den; tn = -tn; sn = -sn; }
            if (tn < 0 || sn < 0) continue;
            i128 x = p[0] * den + tn * v[0], y = p[1] * den + tn * v[1];
            if (lo * den <= x && x <= hi * den && lo * den <= y && y <= hi * den) count++;
        }
    }
    printf("%d\n", count);

    auto [p1, v1] = stones[0];
    u128 m[6][7];
    int row = 0;
    for (int s = 1; s <= 2; s++) {
        auto [pa, va] = stones[s];
        Vec3 dv = sub(v1, va), dp = sub(p1, pa), rhs = sub(cross(p1, v1), cross(pa, va));
        i128 coef[3][6] = {
            {0, dv[2], -dv[1], 0, -dp[2], dp[1]},
            {-dv[2], 0, dv[0], dp[2], 0, -dp[0]},
            {dv[1], -dv[0], 0, -dp[1], dp[0], 0},
        };
        for (int k = 0; k < 3; k++, row++) {
            for (int cc = 0; cc < 6; cc++) m[row][cc] = tomod(coef[k][cc]);
            m[row][6] = tomod(rhs[k]);
        }
    }
    for (int col = 0; col < 6; col++) {
        int piv = col;
        while (m[piv][col] == 0) piv++;
        for (int cc = 0; cc < 7; cc++) swap(m[col][cc], m[piv][cc]);
        u128 inv = powmod(m[col][col], M - 2);
        for (int cc = 0; cc < 7; cc++) m[col][cc] = mulmod(m[col][cc], inv);
        for (int r = 0; r < 6; r++) {
            if (r != col && m[r][col] != 0) {
                u128 fct = m[r][col];
                for (int cc = 0; cc < 7; cc++) m[r][cc] = (m[r][cc] + M - mulmod(fct, m[col][cc])) % M;
            }
        }
    }
    long long sum = 0;
    for (int i = 0; i < 3; i++) sum += m[i][6] > M / 2 ? (long long)((i128)m[i][6] - (i128)M) : (long long)m[i][6];
    printf("%lld\n", sum);
}
