// Emulate both decoders; v2 enumerates all submasks of the floating bits.
#include <bits/stdc++.h>
using namespace std;
typedef unsigned long long u64;
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    unordered_map<u64, u64> mem1, mem2;
    u64 ones = 0, fl = 0;
    string line;
    while (getline(in, line)) {
        if (line.rfind("mask", 0) == 0) {
            string m = line.substr(7);
            ones = fl = 0;
            for (char c : m) {
                ones = ones << 1 | (c == '1');
                fl = fl << 1 | (c == 'X');
            }
        } else if (!line.empty()) {
            u64 a, v;
            sscanf(line.c_str(), "mem[%llu] = %llu", &a, &v);
            mem1[a] = (v & fl) | ones;
            u64 base = (a | ones) & ~fl, s = fl;
            for (;;) {
                mem2[base | s] = v;
                if (s == 0) break;
                s = (s - 1) & fl;
            }
        }
    }
    u64 t1 = 0, t2 = 0;
    for (auto& [k, v] : mem1) t1 += v;
    for (auto& [k, v] : mem2) t2 += v;
    printf("%llu\n%llu\n", t1, t2);
}
