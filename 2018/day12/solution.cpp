// Keep the plant pattern as (offset, trimmed string); once the pattern stops changing shape it just drifts, so extrapolate.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <set>
#include <string>
#include <vector>
using namespace std;

string init0;
set<string> rules;

pair<long long, string> trim(long long off, const string& s) {
    size_t a = s.find('#');
    if (a == string::npos) return {off, ""};
    size_t b = s.rfind('#');
    return {off + (long long)a, s.substr(a, b - a + 1)};
}

long long total(long long off, const string& s) {
    long long t = 0;
    for (size_t i = 0; i < s.size(); i++) if (s[i] == '#') t += off + i;
    return t;
}

long long after(long long gens) {
    auto [off, s] = trim(0, init0);
    for (long long g = 0; g < gens; g++) {
        string p = "...." + s + "....", nw;
        for (size_t i = 0; i + 5 <= p.size(); i++) nw += rules.count(p.substr(i, 5)) ? '#' : '.';
        auto [noff, ns] = trim(off - 2, nw);
        if (ns == s) {  // same shape: it only slides by (noff - off) each generation
            long long n = count(ns.begin(), ns.end(), '#');
            return total(noff, ns) + n * (noff - off) * (gens - g - 1);
        }
        off = noff;
        s = ns;
    }
    return total(off, s);
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    getline(in, line);
    init0 = line.substr(line.find(": ") + 2);
    while (!init0.empty() && isspace((unsigned char)init0.back())) init0.pop_back();
    while (getline(in, line)) {
        while (!line.empty() && isspace((unsigned char)line.back())) line.pop_back();
        if (line.size() >= 5 && line.back() == '#') rules.insert(line.substr(0, 5));
    }
    cout << after(20) << "\n" << after(50000000000LL) << "\n";
}
