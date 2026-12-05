// Assembunny interpreter with out; try a = 1, 2, ... and accept the first whose output alternates 0,1 until a machine state repeats.
#include <array>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <set>
#include <sstream>
#include <string>
#include <vector>
using namespace std;
typedef long long ll;

// Arg is a register index (isReg) or an immediate value.
struct Arg {
    bool isReg = false;
    ll v = 0;
};

struct Ins {
    string op;
    Arg a, b;
};

Arg parseArg(const string& s) {
    if (s.size() == 1 && s[0] >= 'a' && s[0] <= 'd') return {true, s[0] - 'a'};
    return {false, stoll(s)};
}

bool signalOk(const vector<Ins>& prog, ll a) {
    ll reg[4] = {a, 0, 0, 0};
    auto val = [&](const Arg& x) { return x.isReg ? reg[x.v] : x.v; };
    ll pc = 0, expect = 0;
    set<array<ll, 5>> seen;
    while (pc >= 0 && pc < (ll)prog.size()) {
        const Ins& in = prog[pc];
        if (in.op == "cpy") { if (in.b.isReg) reg[in.b.v] = val(in.a); }
        else if (in.op == "inc") reg[in.a.v]++;
        else if (in.op == "dec") reg[in.a.v]--;
        else if (in.op == "jnz") { if (val(in.a) != 0) { pc += val(in.b); continue; } }
        else if (in.op == "out") {
            if (val(in.a) != expect) return false;
            expect ^= 1;
            // same state again means the pattern repeats forever
            if (!seen.insert({pc, reg[0], reg[1], reg[2], reg[3]}).second) return true;
        }
        pc++;
    }
    return false;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<Ins> prog;
    string line;
    while (getline(in, line)) {
        istringstream ss(line);
        vector<string> f;
        string t;
        while (ss >> t) f.push_back(t);
        if (f.empty()) continue;
        Ins i{f[0], parseArg(f[1]), {}};
        if (f.size() > 2) i.b = parseArg(f[2]);
        prog.push_back(i);
    }
    ll a = 1;
    while (!signalOk(prog, a)) a++;
    printf("%lld\n*\n", a);
}
