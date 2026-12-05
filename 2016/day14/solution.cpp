// Lazily extend a list of (optionally stretched) MD5 hashes in parallel blocks; a key is an index whose first
// triple char appears five times in a row in one of the next 1000 hashes.
#include <cmath>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <string>
#include <thread>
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

struct Info { int triple; unsigned quint; };

static int nibble(unsigned char c) { return c <= '9' ? c - '0' : c - 'a' + 10; }

static Info analyse(const unsigned char* s) {
    Info r{-1, 0};
    for (int i = 0; i < 30; i++) {
        if (s[i] == s[i+1] && s[i] == s[i+2]) {
            int v = nibble(s[i]);
            if (r.triple < 0) r.triple = v;
            if (i + 4 < 32 && s[i] == s[i+3] && s[i] == s[i+4]) r.quint |= 1u << v;
        }
    }
    return r;
}

static Info hashInfo(const string& salt, int i, int stretch) {
    string m = salt + to_string(i);
    unsigned char d[16], h[32];
    md5((const unsigned char*)m.data(), m.size(), d);
    to_hex(d, h);
    for (int k = 0; k < stretch; k++) { md5(h, 32, d); to_hex(d, h); }
    return analyse(h);
}

static int nthKey(const string& salt, int stretch, int want) {
    int workers = max(1u, thread::hardware_concurrency());
    const int block = 2048;
    vector<Info> infos;
    int keys = 0;
    for (int i = 0;; i++) {
        while ((int)infos.size() < i + 1001) {
            int start = infos.size();
            vector<Info> out(block);
            vector<thread> ts;
            for (int w = 0; w < workers; w++)
                ts.emplace_back([&, w] {
                    for (int j = w; j < block; j += workers) out[j] = hashInfo(salt, start + j, stretch);
                });
            for (auto& t : ts) t.join();
            infos.insert(infos.end(), out.begin(), out.end());
        }
        int t = infos[i].triple;
        if (t >= 0) {
            bool ok = false;
            for (int j = i + 1; j <= i + 1000 && !ok; j++) ok = infos[j].quint >> t & 1;
            if (ok && ++keys == want) return i;
        }
    }
}

int main(int argc, char** argv) {
    md5_init();
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string salt; in >> salt;
    printf("%d\n", nthKey(salt, 0, 64));
    printf("%d\n", nthKey(salt, 2016, 64));
}
