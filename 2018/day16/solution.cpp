// Part 1: count samples matching >=3 of the 16 opcodes. Part 2: resolve opcode numbers by
// elimination over the samples, then run the test program and report register 0.
#include <array>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

using Regs = array<long, 4>;

Regs run(int op, int a, int b, int c, Regs r) {
    long ra = a < 4 ? r[a] : 0, rb = b < 4 ? r[b] : 0;
    long v;
    switch (op) {
        case 0: v = ra + rb; break;
        case 1: v = ra + b; break;
        case 2: v = ra * rb; break;
        case 3: v = ra * b; break;
        case 4: v = ra & rb; break;
        case 5: v = ra & b; break;
        case 6: v = ra | rb; break;
        case 7: v = ra | b; break;
        case 8: v = ra; break;
        case 9: v = a; break;
        case 10: v = a > rb; break;
        case 11: v = ra > b; break;
        case 12: v = ra > rb; break;
        case 13: v = a == rb; break;
        case 14: v = ra == b; break;
        default: v = ra == rb;
    }
    r[c] = v;
    return r;
}

vector<int> nums(const string& s) {
    vector<int> out;
    for (size_t i = 0; i < s.size();) {
        if (isdigit(s[i])) {
            int v = 0;
            while (i < s.size() && isdigit(s[i])) v = v * 10 + (s[i++] - '0');
            out.push_back(v);
        } else i++;
    }
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines;
    string line;
    while (getline(in, line)) lines.push_back(line);
    unsigned possible[16];
    for (auto& p : possible) p = 0xFFFF;
    size_t i = 0;
    int p1 = 0;
    while (i < lines.size() && lines[i].rfind("Before", 0) == 0) {
        auto bf = nums(lines[i]), ins = nums(lines[i + 1]), af = nums(lines[i + 2]);
        Regs before, after;
        for (int k = 0; k < 4; k++) { before[k] = bf[k]; after[k] = af[k]; }
        unsigned mask = 0;
        int cnt = 0;
        for (int op = 0; op < 16; op++)
            if (run(op, ins[1], ins[2], ins[3], before) == after) { mask |= 1u << op; cnt++; }
        if (cnt >= 3) p1++;
        possible[ins[0]] &= mask;
        i += 4;
    }
    int mapping[16];
    bool assigned[16] = {};
    for (int step = 0; step < 16; step++) {
        for (int n = 0; n < 16; n++) {
            if (!assigned[n] && __builtin_popcount(possible[n]) == 1) {
                int op = __builtin_ctz(possible[n]);
                mapping[n] = op;
                assigned[n] = true;
                for (auto& p : possible) p &= ~(1u << op);
                break;
            }
        }
    }
    Regs r = {0, 0, 0, 0};
    for (; i < lines.size(); i++) {
        auto v = nums(lines[i]);
        if (v.size() == 4) r = run(mapping[v[0]], v[1], v[2], v[3], r);
    }
    cout << p1 << "\n" << r[0] << "\n";
}
