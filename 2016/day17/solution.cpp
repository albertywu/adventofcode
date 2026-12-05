// BFS over (room, path) states; doors open per MD5(passcode+path). Part 1 = first path to the vault,
// part 2 = length of the longest path that reaches it (paths stop at the vault).
#include <cmath>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <string>
#include <vector>
using namespace std;

// ---- MD5 (own implementation) ----
static const unsigned MD5_S[64] = {7,12,17,22,7,12,17,22,7,12,17,22,7,12,17,22,5,9,14,20,5,9,14,20,5,9,14,20,5,9,14,20,4,11,16,23,4,11,16,23,4,11,16,23,4,11,16,23,6,10,15,21,6,10,15,21,6,10,15,21,6,10,15,21};
static unsigned MD5_K[64];
static void md5_init() {
    for (int i = 0; i < 64; i++) MD5_K[i] = (unsigned)(fabs(sin(i + 1.0)) * 4294967296.0);
}
static void md5_compress(unsigned st[4], const unsigned char* chunk) {
    unsigned m[16];
    for (int i = 0; i < 16; i++)
        m[i] = chunk[4*i] | (chunk[4*i+1] << 8) | (chunk[4*i+2] << 16) | ((unsigned)chunk[4*i+3] << 24);
    unsigned a = st[0], b = st[1], c = st[2], d = st[3];
    for (int i = 0; i < 64; i++) {
        unsigned f; int g;
        if (i < 16) { f = (b & c) | (~b & d); g = i; }
        else if (i < 32) { f = (d & b) | (~d & c); g = (5 * i + 1) % 16; }
        else if (i < 48) { f = b ^ c ^ d; g = (3 * i + 5) % 16; }
        else { f = c ^ (b | ~d); g = (7 * i) % 16; }
        f = f + a + MD5_K[i] + m[g];
        a = d; d = c; c = b;
        b = b + ((f << MD5_S[i]) | (f >> (32 - MD5_S[i])));
    }
    st[0] += a; st[1] += b; st[2] += c; st[3] += d;
}
// digest of msg[0..len) written to out[16]
static void md5(const unsigned char* msg, size_t len, unsigned char out[16]) {
    unsigned st[4] = {0x67452301u, 0xefcdab89u, 0x98badcfeu, 0x10325476u};
    size_t full = len / 64 * 64;
    for (size_t off = 0; off < full; off += 64) md5_compress(st, msg + off);
    unsigned char tail[128] = {0};
    size_t rest = len - full;
    memcpy(tail, msg + full, rest);
    tail[rest] = 0x80;
    size_t n = rest < 56 ? 64 : 128;
    unsigned long long bits = (unsigned long long)len * 8;
    for (int i = 0; i < 8; i++) tail[n - 8 + i] = (unsigned char)(bits >> (8 * i));
    for (size_t off = 0; off < n; off += 64) md5_compress(st, tail + off);
    for (int i = 0; i < 4; i++) for (int j = 0; j < 4; j++) out[4*i + j] = (st[i] >> (8 * j)) & 255;
}
// lowercase hex of a 16-byte digest into out[32]
static void to_hex(const unsigned char d[16], unsigned char out[32]) {
    static const char* H = "0123456789abcdef";
    for (int i = 0; i < 16; i++) { out[2*i] = H[d[i] >> 4]; out[2*i+1] = H[d[i] & 15]; }
}
static std::string md5_hex(const std::string& s) {
    unsigned char d[16], h[32];
    md5((const unsigned char*)s.data(), s.size(), d);
    to_hex(d, h);
    return std::string((char*)h, 32);
}
// ---- end MD5 ----

struct State { int x, y; string path; };

int main(int argc, char** argv) {
    md5_init();
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string pw; in >> pw;
    const char dc[4] = {'U', 'D', 'L', 'R'};
    const int dx[4] = {0, 0, -1, 1}, dy[4] = {-1, 1, 0, 0};
    string shortest; bool found = false; size_t longest = 0;
    vector<State> level = {{0, 0, ""}};
    while (!level.empty()) {
        vector<State> next;
        for (auto& s : level) {
            if (s.x == 3 && s.y == 3) {
                if (!found) { shortest = s.path; found = true; }
                longest = s.path.size();
                continue;
            }
            string h = md5_hex(pw + s.path);
            for (int i = 0; i < 4; i++) {
                int nx = s.x + dx[i], ny = s.y + dy[i];
                if (strchr("bcdef", h[i]) && nx >= 0 && nx < 4 && ny >= 0 && ny < 4)
                    next.push_back({nx, ny, s.path + dc[i]});
            }
        }
        level = next;
    }
    printf("%s\n%zu\n", shortest.c_str(), longest);
}
