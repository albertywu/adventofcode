// Day 22: every shuffle is a linear map x -> a*x + b (mod n) on card positions, and maps compose.
// Part 2 raises the map to the k-th power in closed form and inverts it (n is prime).
#include <cstdio>
#include <fstream>
#include <string>
#include <tuple>
#include <utility>
#include <vector>

typedef __int128 i128;
typedef long long ll;

i128 powmod(i128 b, i128 e, i128 n) {
    i128 r = 1;
    b %= n;
    for (; e > 0; e >>= 1) {
        if (e & 1) r = r * b % n;
        b = b * b % n;
    }
    return r;
}

i128 inv(i128 x, i128 n) { return powmod(x, n - 2, n); }  // n is prime

// Returns (a, b) with position' = a*position + b (mod n).
std::pair<i128, i128> shuffle(const std::vector<std::string>& lines, ll n) {
    i128 a = 1, b = 0;
    for (auto& line : lines) {
        ll arg = line.rfind("deal into", 0) == 0 ? 0 : std::stoll(line.substr(line.rfind(' ') + 1));
        i128 ma, mb;
        if (line.rfind("deal into", 0) == 0) { ma = n - 1; mb = n - 1; }
        else if (line.rfind("cut", 0) == 0) { ma = 1; mb = ((-arg) % n + n) % n; }
        else { ma = arg % n; mb = 0; }
        // apply the new map after the existing one
        a = ma * a % n;
        b = (ma * b + mb) % n;
    }
    return {a, b};
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::string> lines;
    std::string line;
    while (std::getline(f, line)) if (!line.empty()) lines.push_back(line);
    auto [a, b] = shuffle(lines, 10007);
    printf("%lld\n", (ll)((a * 2019 + b) % 10007));

    const ll M = 119315717514047LL, K = 101741582076661LL;
    std::tie(a, b) = shuffle(lines, M);
    i128 ak = powmod(a, K, M);
    i128 bk = b * (ak + M - 1) % M * inv(a + M - 1, M) % M;  // b * (a^k - 1) / (a - 1)
    // card c with a^k*c + bk == 2020
    printf("%lld\n", (ll)((2020 + M - bk) % M * inv(ak, M) % M));
}
