// Day 4: smallest period p such that, within each residue class mod p, all non-'?' characters agree.
// Part 1 sums the period of every line; part 2 takes the period of all lines joined.
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

static size_t period(const string& s) {
    size_t n = s.size();
    for (size_t p = 1; p <= n; p++) {
        vector<char> seen(p, 0);
        bool ok = true;
        for (size_t i = 0; i < n && ok; i++) {
            if (s[i] == '?') continue;
            size_t k = i % p;
            if (!seen[k]) seen[k] = s[i];
            else if (seen[k] != s[i]) ok = false;
        }
        if (ok) return p;
    }
    return n;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line, all;
    size_t sum = 0;
    while (in >> line) {
        sum += period(line);
        all += line;
    }
    cout << sum << "\n";
    cout << period(all) << "\n";
}
