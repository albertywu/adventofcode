// Day 13: parse packets into a tree, compare recursively; part 2 counts packets below each divider.
#include <bits/stdc++.h>
using namespace std;

struct V {
    bool isNum = false;
    int n = 0;
    vector<V> l;
};

V parse(const string& s, size_t& i) {
    V v;
    if (s[i] == '[') {
        i++;
        while (s[i] != ']') {
            if (s[i] == ',') i++;
            v.l.push_back(parse(s, i));
        }
        i++;
    } else {
        v.isNum = true;
        while (isdigit(s[i])) v.n = v.n * 10 + (s[i++] - '0');
    }
    return v;
}

int cmp(const V& a, const V& b) {
    if (a.isNum && b.isNum) return (a.n > b.n) - (a.n < b.n);
    if (a.isNum) { V t; t.l.push_back(a); return cmp(t, b); }
    if (b.isNum) { V t; t.l.push_back(b); return cmp(a, t); }
    for (size_t i = 0; i < a.l.size() && i < b.l.size(); i++)
        if (int c = cmp(a.l[i], b.l[i])) return c;
    return (a.l.size() > b.l.size()) - (a.l.size() < b.l.size());
}

V divider(int n) {
    V x; x.isNum = true; x.n = n;
    V in; in.l.push_back(x);
    V out; out.l.push_back(in);
    return out;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<V> pk;
    string line;
    while (getline(f, line)) {
        if (line.find_first_not_of(" \r\t") == string::npos) continue;
        size_t i = 0;
        pk.push_back(parse(line, i));
    }
    int p1 = 0;
    for (size_t i = 0; i < pk.size() / 2; i++)
        if (cmp(pk[2 * i], pk[2 * i + 1]) < 0) p1 += i + 1;
    V d2 = divider(2), d6 = divider(6);
    int i2 = 1, i6 = 2;
    for (auto& p : pk) {
        if (cmp(p, d2) < 0) { i2++; i6++; }
        else if (cmp(p, d6) < 0) i6++;
    }
    printf("%d\n%d\n", p1, i2 * i6);
}
