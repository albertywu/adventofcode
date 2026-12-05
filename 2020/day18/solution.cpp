// Recursive-descent evaluator; part 1: + and * share precedence, part 2: + binds tighter than *.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
struct Parser {
    vector<string> toks;
    size_t pos = 0;
    bool adv;
    bool is(const char* s) { return pos < toks.size() && toks[pos] == s; }
    ll atom() {
        string t = toks[pos++];
        if (t == "(") {
            ll v = adv ? mul() : flat();
            pos++;
            return v;
        }
        return stoll(t);
    }
    ll flat() {
        ll v = atom();
        while (is("+") || is("*")) {
            bool plus = toks[pos++] == "+";
            ll r = atom();
            v = plus ? v + r : v * r;
        }
        return v;
    }
    ll add() {
        ll v = atom();
        while (is("+")) pos++, v += atom();
        return v;
    }
    ll mul() {
        ll v = add();
        while (is("*")) pos++, v *= add();
        return v;
    }
};
ll evaluate(const string& s, bool adv) {
    string sp;
    for (char c : s) {
        if (c == '(') sp += "( ";
        else if (c == ')') sp += " )";
        else sp += c;
    }
    Parser p;
    p.adv = adv;
    stringstream ss(sp);
    string t;
    while (ss >> t) p.toks.push_back(t);
    return adv ? p.mul() : p.flat();
}
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l;
    ll a = 0, b = 0;
    while (getline(in, l)) {
        if (l.empty()) continue;
        a += evaluate(l, false);
        b += evaluate(l, true);
    }
    printf("%lld\n%lld\n", a, b);
}
