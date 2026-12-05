// Day 21: evaluate the monkey expression tree; for part 2 find the branch of root that depends on "humn" and invert
// each operation on the way down to solve for humn.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

struct M { bool isNum; ll val; string l, r; char op; };
map<string, M> ms;

ll ev(const string& n) {
    const M& m = ms[n];
    if (m.isNum) return m.val;
    ll a = ev(m.l), b = ev(m.r);
    switch (m.op) {
        case '+': return a + b;
        case '-': return a - b;
        case '*': return a * b;
    }
    return a / b;
}

bool hasHumn(const string& n) {
    if (n == "humn") return true;
    const M& m = ms[n];
    return !m.isNum && (hasHumn(m.l) || hasHumn(m.r));
}

ll solve(const string& n, ll target) {
    if (n == "humn") return target;
    M m = ms[n];
    if (hasHumn(m.l)) {
        ll v = ev(m.r);
        switch (m.op) {
            case '+': return solve(m.l, target - v);
            case '-': return solve(m.l, target + v);
            case '*': return solve(m.l, target / v);
        }
        return solve(m.l, target * v);
    }
    ll v = ev(m.l);
    switch (m.op) {
        case '+': return solve(m.r, target - v);
        case '-': return solve(m.r, v - target);
        case '*': return solve(m.r, target / v);
    }
    return solve(m.r, v / target);
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(f, line)) {
        if (line.find(':') == string::npos) continue;
        string name = line.substr(0, line.find(':'));
        stringstream ss(line.substr(line.find(':') + 1));
        vector<string> t;
        string tok;
        while (ss >> tok) t.push_back(tok);
        if (t.size() == 1) ms[name] = {true, stoll(t[0]), "", "", 0};
        else ms[name] = {false, 0, t[0], t[2], t[1][0]};
    }
    printf("%lld\n", ev("root"));
    M root = ms["root"];
    printf("%lld\n", hasHumn(root.l) ? solve(root.l, ev(root.r)) : solve(root.r, ev(root.l)));
}
