// Track counts of adjacent pairs instead of the polymer; each step maps pair AB -> AC and CB.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
using namespace std;

typedef long long ll;

ll solve(const string& t, const map<string, char>& rules, int steps) {
    map<string, ll> pairs;
    for (size_t i = 0; i + 1 < t.size(); i++) pairs[t.substr(i, 2)]++;
    for (int s = 0; s < steps; s++) {
        map<string, ll> next;
        for (auto& [p, n] : pairs) {
            char c = rules.at(p);
            next[string{p[0], c}] += n;
            next[string{c, p[1]}] += n;
        }
        pairs = next;
    }
    map<char, ll> letters;
    for (auto& [p, n] : pairs) letters[p[0]] += n;
    letters[t.back()]++;
    ll lo = -1, hi = 0;
    for (auto& [c, n] : letters) {
        hi = max(hi, n);
        if (lo < 0 || n < lo) lo = n;
    }
    return hi - lo;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string head, line;
    getline(in, head);
    getline(in, line);
    map<string, char> rules;
    while (getline(in, line))
        if (line.size() >= 7) rules[line.substr(0, 2)] = line[6];
    cout << solve(head, rules, 10) << "\n" << solve(head, rules, 40) << "\n";
}
