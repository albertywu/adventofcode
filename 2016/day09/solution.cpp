// Decompressed length without expanding: v1 skips marker data, v2 recurses into repeated data.
#include <bits/stdc++.h>
using namespace std;

long long length(const string& s, bool recurse) {
    long long n = 0;
    size_t i = 0;
    while (i < s.size()) {
        if (s[i] == '(') {
            size_t end = s.find(')', i);
            long long ln, rep;
            sscanf(s.substr(i, end - i + 1).c_str(), "(%lldx%lld)", &ln, &rep);
            i = end + 1;
            n += rep * (recurse ? length(s.substr(i, ln), true) : ln);
            i += ln;
        } else { n++; i++; }
    }
    return n;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string s, t;
    while (in >> t) s += t;
    printf("%lld\n%lld\n", length(s, false), length(s, true));
}
