// Day 8: tiny VM (acc/jmp/nop). Part 1: acc at first repeated instruction. Part 2: flip one jmp/nop so it terminates.
#include <bits/stdc++.h>
using namespace std;

typedef vector<pair<string, int>> Prog;

pair<int, bool> run(const Prog& p) {
    int acc = 0, pc = 0;
    vector<bool> seen(p.size());
    while (pc >= 0 && pc < (int)p.size() && !seen[pc]) {
        seen[pc] = true;
        auto& [op, a] = p[pc];
        if (op == "acc") { acc += a; pc++; }
        else if (op == "jmp") pc += a;
        else pc++;
    }
    return {acc, pc == (int)p.size()};
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    Prog prog;
    string op;
    int a;
    while (in >> op >> a) prog.push_back({op, a});
    printf("%d\n", run(prog).first);
    for (size_t i = 0; i < prog.size(); i++) {
        if (prog[i].first == "acc") continue;
        Prog p = prog;
        p[i].first = prog[i].first == "jmp" ? "nop" : "jmp";
        auto [acc, ok] = run(p);
        if (ok) { printf("%d\n", acc); break; }
    }
}
