// Day 4: brute-force the smallest number so md5(key + number) starts with 5 (then 6) hex zeros.
// Includes a from-scratch MD5 implementation (std only).
#include <cmath>
#include <cstdint>
#include <cstring>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

static const uint32_t S[64] = {7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9,
                               14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
                               4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21};

static uint32_t rotl(uint32_t x, uint32_t n) { return (x << n) | (x >> (32 - n)); }

void md5(const std::string& msg, uint8_t out[16]) {
    uint32_t k[64];
    for (int i = 0; i < 64; i++) k[i] = (uint32_t)(std::fabs(std::sin(i + 1.0)) * 4294967296.0);
    uint32_t a0 = 0x67452301, b0 = 0xefcdab89, c0 = 0x98badcfe, d0 = 0x10325476;
    std::vector<uint8_t> data(msg.begin(), msg.end());
    data.push_back(0x80);
    while (data.size() % 64 != 56) data.push_back(0);
    uint64_t bits = (uint64_t)msg.size() * 8;
    for (int i = 0; i < 8; i++) data.push_back((bits >> (8 * i)) & 0xff);
    for (size_t off = 0; off < data.size(); off += 64) {
        uint32_t m[16];
        for (int i = 0; i < 16; i++)
            m[i] = data[off + 4 * i] | (data[off + 4 * i + 1] << 8) | (data[off + 4 * i + 2] << 16) |
                   ((uint32_t)data[off + 4 * i + 3] << 24);
        uint32_t a = a0, b = b0, c = c0, d = d0;
        for (int i = 0; i < 64; i++) {
            uint32_t f, g;
            if (i < 16) { f = (b & c) | (~b & d); g = i; }
            else if (i < 32) { f = (d & b) | (~d & c); g = (5 * i + 1) % 16; }
            else if (i < 48) { f = b ^ c ^ d; g = (3 * i + 5) % 16; }
            else { f = c ^ (b | ~d); g = (7 * i) % 16; }
            f = f + a + k[i] + m[g];
            a = d; d = c; c = b;
            b = b + rotl(f, S[i]);
        }
        a0 += a; b0 += b; c0 += c; d0 += d;
    }
    uint32_t v[4] = {a0, b0, c0, d0};
    for (int i = 0; i < 4; i++)
        for (int j = 0; j < 4; j++) out[i * 4 + j] = (v[i] >> (8 * j)) & 0xff;
}

// zeros = number of leading hex zeros required.
long mine(const std::string& key, int zeros, long start) {
    for (long n = start;; n++) {
        uint8_t h[16];
        md5(key + std::to_string(n), h);
        bool ok = true;
        for (int i = 0; i < zeros && ok; i++) ok = ((h[i / 2] >> (i % 2 == 0 ? 4 : 0)) & 0xf) == 0;
        if (ok) return n;
    }
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string key;
    std::getline(f, key);
    long p1 = mine(key, 5, 1);
    std::cout << p1 << "\n" << mine(key, 6, p1) << "\n";
}
