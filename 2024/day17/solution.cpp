// Part 1: interpreter. Part 2: the program consumes A three bits per loop, so build A from the
// most significant octal digit down, keeping candidates whose output equals the program's tail.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

vector<int> prog;
ll B0, C0;

vector<int> run(ll a, ll b, ll c) {
    vector<int> out;
    size_t ip = 0;
    while (ip + 1 < prog.size()) {
        int op = prog[ip], arg = prog[ip + 1];
        ll combo[8] = {0, 1, 2, 3, a, b, c, 0};
        ll cv = combo[arg];
        ip += 2;
        switch (op) {
            case 0: a >>= cv; break;
            case 1: b ^= arg; break;
            case 2: b = cv & 7; break;
            case 3: if (a) ip = arg; break;
            case 4: b ^= c; break;
            case 5: out.push_back(cv & 7); break;
            case 6: b = a >> cv; break;
            case 7: c = a >> cv; break;
        }
    }
    return out;
}

bool findA(ll a, int i, ll& res) {
    if (i < 0) { res = a; return true; }
    vector<int> tail(prog.begin() + i, prog.end());
    for (int k = 0; k < 8; k++) {
        ll cand = a * 8 + k;
        if (cand && run(cand, B0, C0) == tail && findA(cand, i - 1, res)) return true;
    }
    return false;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<ll> regs;
    while (getline(f, line)) {
        if (line.rfind("Program: ", 0) == 0) {
            stringstream ss(line.substr(9));
            string tok;
            while (getline(ss, tok, ',')) prog.push_back(stoi(tok));
        } else if (line.rfind("Register", 0) == 0) {
            regs.push_back(stoll(line.substr(line.find(':') + 1)));
        }
    }
    B0 = regs[1]; C0 = regs[2];
    auto out = run(regs[0], B0, C0);
    for (size_t i = 0; i < out.size(); i++) printf(i ? ",%d" : "%d", out[i]);
    printf("\n");
    ll res;
    if (findA(0, (int)prog.size() - 1, res)) printf("%lld\n", res);
    else printf("-1\n");
}
