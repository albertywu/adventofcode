// Brute-force md5(door id + counter) for hashes with five leading zeros (hex); own MD5 implementation.
// Part 1 reads the 6th hex digit in order; part 2 uses it as a position and the 7th digit as the character.
#include <bits/stdc++.h>
using namespace std;

// Minimal MD5 (RFC 1321) returning the 16-byte digest.
array<uint8_t, 16> md5(const string& msg) {
    static const uint32_t S[64] = {7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9,
                                   14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
                                   4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21};
    static uint32_t K[64];
    static bool init = false;
    if (!init) {
        for (int i = 0; i < 64; i++) K[i] = (uint32_t)(fabs(sin(i + 1.0)) * 4294967296.0);
        init = true;
    }
    uint32_t a0 = 0x67452301, b0 = 0xefcdab89, c0 = 0x98badcfe, d0 = 0x10325476;
    string data = msg;
    data.push_back((char)0x80);
    while (data.size() % 64 != 56) data.push_back(0);
    uint64_t bits = (uint64_t)msg.size() * 8;
    for (int i = 0; i < 8; i++) data.push_back((char)(bits >> (8 * i)));
    for (size_t off = 0; off < data.size(); off += 64) {
        uint32_t m[16];
        for (int i = 0; i < 16; i++) {
            m[i] = 0;
            for (int j = 3; j >= 0; j--) m[i] = (m[i] << 8) | (uint8_t)data[off + 4 * i + j];
        }
        uint32_t a = a0, b = b0, c = c0, d = d0;
        for (int i = 0; i < 64; i++) {
            uint32_t f, g;
            if (i < 16) { f = (b & c) | (~b & d); g = i; }
            else if (i < 32) { f = (d & b) | (~d & c); g = (5 * i + 1) % 16; }
            else if (i < 48) { f = b ^ c ^ d; g = (3 * i + 5) % 16; }
            else { f = c ^ (b | ~d); g = (7 * i) % 16; }
            f = f + a + K[i] + m[g];
            a = d; d = c; c = b;
            b = b + ((f << S[i]) | (f >> (32 - S[i])));
        }
        a0 += a; b0 += b; c0 += c; d0 += d;
    }
    array<uint8_t, 16> out;
    uint32_t v[4] = {a0, b0, c0, d0};
    for (int i = 0; i < 4; i++)
        for (int j = 0; j < 4; j++) out[4 * i + j] = (uint8_t)(v[i] >> (8 * j));
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string id;
    in >> id;
    const char* hex = "0123456789abcdef";
    string p1, p2(8, '_');
    int found = 0;
    for (long i = 0; found < 8; i++) {
        auto h = md5(id + to_string(i));
        if (h[0] || h[1] || (h[2] >> 4)) continue;
        int sixth = h[2] & 15;
        if (p1.size() < 8) p1 += hex[sixth];
        if (sixth < 8 && p2[sixth] == '_') { p2[sixth] = hex[h[3] >> 4]; found++; }
    }
    printf("%s\n%s\n", p1.c_str(), p2.c_str());
}
