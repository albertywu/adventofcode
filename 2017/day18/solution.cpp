// Part 1: run one program until the first non-zero rcv. Part 2: run two programs (p = 0/1) with message queues until both block.
#include <deque>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;
typedef long long ll;

struct Ins { string op, x, y; };
vector<Ins> prog;

struct Prog {
    ll reg[26] = {0};
    ll pc = 0;
    deque<ll> q;
    int sent = 0;
    explicit Prog(ll pid) { reg['p' - 'a'] = pid; }
    ll val(const string& s) {
        if (s[0] >= 'a' && s[0] <= 'z') return reg[s[0] - 'a'];
        return stoll(s);
    }
    ll& r(const string& s) { return reg[s[0] - 'a']; }
    // Runs until blocked/terminated; in part-1 mode returns true and sets freq on the first non-zero rcv.
    bool run(deque<ll>& out, bool part1, ll& freq) {
        ll last = 0;
        while (pc >= 0 && pc < (ll)prog.size()) {
            const Ins& in = prog[pc];
            if (in.op == "snd") { last = val(in.x); out.push_back(last); sent++; }
            else if (in.op == "set") r(in.x) = val(in.y);
            else if (in.op == "add") r(in.x) = val(in.x) + val(in.y);
            else if (in.op == "mul") r(in.x) = val(in.x) * val(in.y);
            else if (in.op == "mod") r(in.x) = val(in.x) % val(in.y);
            else if (in.op == "rcv") {
                if (part1) { if (val(in.x) != 0) { freq = last; return true; } }
                else if (!q.empty()) { r(in.x) = q.front(); q.pop_front(); }
                else return false;
            } else if (in.op == "jgz" && val(in.x) > 0) { pc += val(in.y); continue; }
            pc++;
        }
        return false;
    }
};

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) {
        stringstream ss(line);
        Ins i;
        if (ss >> i.op >> i.x) { if (!(ss >> i.y)) i.y = "0"; prog.push_back(i); }
    }
    deque<ll> sink;
    ll freq = 0;
    Prog solo(0);
    if (solo.run(sink, true, freq)) cout << freq << "\n"; else cout << "None\n";
    Prog p0(0), p1(1);
    for (;;) {
        int n0 = p0.sent, n1 = p1.sent;
        p0.run(p1.q, false, freq);
        p1.run(p0.q, false, freq);
        if (p0.sent == n0 && p1.sent == n1) break;
    }
    cout << p1.sent << "\n";
}
