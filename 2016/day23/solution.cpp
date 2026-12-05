// Assembunny interpreter with tgl; a peephole fuses the cpy/inc/dec/jnz multiply loop so a=12 runs instantly.
#include <cstdio>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;
typedef long long ll;

// Arg is a register index (isReg) or an immediate value.
struct Arg {
    bool isReg = false;
    ll v = 0;
    bool operator==(const Arg& o) const { return isReg == o.isReg && v == o.v; }
};

struct Ins {
    string op;
    Arg a, b;
    int n;  // operand count
};

Arg parseArg(const string& s) {
    if (s.size() == 1 && s[0] >= 'a' && s[0] <= 'd') return {true, s[0] - 'a'};
    return {false, stoll(s)};
}

ll run(const vector<Ins>& src, ll a0) {
    vector<Ins> prog = src;
    ll reg[4] = {a0, 0, 0, 0};
    auto val = [&](const Arg& x) { return x.isReg ? reg[x.v] : x.v; };
    // cpy X C; inc A; dec C; jnz C -2; dec D; jnz D -5  =>  A += X*D, C = D = 0.
    auto fuse = [&](size_t pc) {
        if (pc + 6 > prog.size()) return false;
        const char* ops[] = {"cpy", "inc", "dec", "jnz", "dec", "jnz"};
        for (int i = 0; i < 6; i++)
            if (prog[pc + i].op != ops[i]) return false;
        auto* w = &prog[pc];
        Arg x = w[0].a, c = w[0].b, a = w[1].a, d = w[4].a;
        if (!(w[2].a == c && w[3].a == c && w[3].b == Arg{false, -2} && w[5].a == d && w[5].b == Arg{false, -5})) return false;
        if (!(a.isReg && c.isReg && d.isReg && a.v != c.v && a.v != d.v && c.v != d.v && !(x == d))) return false;
        reg[a.v] += val(x) * reg[d.v];
        reg[c.v] = 0;
        reg[d.v] = 0;
        return true;
    };
    ll pc = 0;
    while (pc >= 0 && pc < (ll)prog.size()) {
        Ins in = prog[pc];
        if (in.op == "cpy" && fuse(pc)) { pc += 6; continue; }
        if (in.op == "cpy") { if (in.b.isReg) reg[in.b.v] = val(in.a); }
        else if (in.op == "inc") { if (in.a.isReg) reg[in.a.v]++; }
        else if (in.op == "dec") { if (in.a.isReg) reg[in.a.v]--; }
        else if (in.op == "jnz") { if (val(in.a) != 0) { pc += val(in.b); continue; } }
        else if (in.op == "tgl") {
            ll t = pc + val(in.a);
            if (t >= 0 && t < (ll)prog.size()) {
                Ins& ins = prog[t];
                if (ins.n == 1) ins.op = ins.op == "inc" ? "dec" : "inc";
                else ins.op = ins.op == "jnz" ? "cpy" : "jnz";
            }
        }
        pc++;
    }
    return reg[0];
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<Ins> src;
    string line;
    while (getline(in, line)) {
        istringstream ss(line);
        vector<string> f;
        string t;
        while (ss >> t) f.push_back(t);
        if (f.empty()) continue;
        Ins i{f[0], parseArg(f[1]), {}, (int)f.size() - 1};
        if (f.size() > 2) i.b = parseArg(f[2]);
        src.push_back(i);
    }
    printf("%lld\n%lld\n", run(src, 7), run(src, 12));
}
