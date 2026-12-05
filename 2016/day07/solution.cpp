// Split each address into supernet/hypernet parts; TLS = ABBA outside only, SSL = ABA outside with matching BAB inside.
#include <bits/stdc++.h>
using namespace std;

bool abba(const string& s) {
    for (size_t i = 0; i + 3 < s.size(); i++)
        if (s[i] == s[i + 3] && s[i + 1] == s[i + 2] && s[i] != s[i + 1]) return true;
    return false;
}

vector<string> abas(const string& s) {
    vector<string> r;
    for (size_t i = 0; i + 2 < s.size(); i++)
        if (s[i] == s[i + 2] && s[i] != s[i + 1]) r.push_back(s.substr(i, 3));
    return r;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l;
    int p1 = 0, p2 = 0;
    while (in >> l) {
        vector<string> out, hyp;
        string cur;
        for (char ch : l) {
            if (ch == '[') { out.push_back(cur); cur.clear(); }
            else if (ch == ']') { hyp.push_back(cur); cur.clear(); }
            else cur += ch;
        }
        out.push_back(cur);
        bool ao = false, ah = false;
        for (auto& o : out) ao = ao || abba(o);
        for (auto& h : hyp) ah = ah || abba(h);
        p1 += ao && !ah;
        set<string> hs;
        for (auto& h : hyp) for (auto& a : abas(h)) hs.insert(a);
        bool ssl = false;
        for (auto& o : out) for (auto& a : abas(o)) if (hs.count(string{a[1], a[0], a[1]})) ssl = true;
        p2 += ssl;
    }
    printf("%d\n%d\n", p1, p2);
}
