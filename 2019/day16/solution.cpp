// Day 16: part 1 simulates FFT directly (prefix sums per phase); part 2's offset is in the second half, where each
// output digit is just the suffix sum of the digits after it, so only the tail from the offset is computed.
#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <stdexcept>
#include <string>
#include <vector>

std::vector<int> fft(const std::vector<int>& d) {
    int n = d.size();
    std::vector<int> pre(n + 1, 0), out(n);
    for (int i = 0; i < n; i++) pre[i + 1] = pre[i] + d[i];
    for (int i = 0; i < n; i++) {
        int s = 0, sign = 1;
        for (int k = i; k < n; k += 2 * (i + 1)) {
            s += sign * (pre[std::min(k + i + 1, n)] - pre[k]);
            sign = -sign;
        }
        out[i] = std::abs(s) % 10;
    }
    return out;
}

void print8(const std::vector<int>& d) {
    for (int i = 0; i < 8; i++) printf("%d", d[i]);
    printf("\n");
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string text;
    f >> text;
    std::vector<int> digits;
    for (char c : text) digits.push_back(c - '0');
    std::vector<int> d = digits;
    for (int p = 0; p < 100; p++) d = fft(d);
    print8(d);

    size_t offset = std::stoul(text.substr(0, 7)), total = digits.size() * 10000;
    if (offset < total / 2) throw std::runtime_error("offset not in second half");
    std::vector<int> tail(total - offset);
    for (size_t i = 0; i < tail.size(); i++) tail[i] = digits[(offset + i) % digits.size()];
    for (int p = 0; p < 100; p++) {
        int s = 0;
        for (size_t i = tail.size(); i-- > 0;) { s = (s + tail[i]) % 10; tail[i] = s; }
    }
    print8(tail);
}
