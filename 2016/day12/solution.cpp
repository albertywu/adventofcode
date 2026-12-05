// Straightforward assembunny interpreter; part 2 starts with register c = 1.
#include <bits/stdc++.h>
using namespace std;

struct Opd { long long v = 0; bool reg = false; };
struct Ins { string op; Opd x, y; };

Opd operand(const string& s) {
    if (s[0] >= 'a' && s[0] <= 'd') return {s[0] - 'a', true};
    return {stoll(s), false};
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<Ins> prog;
    string l;
    while (getline(f, l)) {
        istringstream s(l);
        string op, a, b;
        if (!(s >> op >> a)) continue;
        Ins in{op, operand(a), {}};
        if (s >> b) in.y = operand(b);
        prog.push_back(in);
    }
    auto run = [&](long long c0) {
        long long r[4] = {0, 0, c0, 0};
        auto get = [&](const Opd& o) { return o.reg ? r[o.v] : o.v; };
        long long pc = 0;
        while (pc >= 0 && pc < (long long)prog.size()) {
            auto& in = prog[pc];
            if (in.op == "cpy") r[in.y.v] = get(in.x);
            else if (in.op == "inc") r[in.x.v]++;
            else if (in.op == "dec") r[in.x.v]--;
            else if (in.op == "jnz" && get(in.x) != 0) { pc += get(in.y); continue; }
            pc++;
        }
        return r[0];
    };
    printf("%lld\n%lld\n", run(0), run(1));
}
