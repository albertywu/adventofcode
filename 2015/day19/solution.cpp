// Part 1: apply every rule at every match, count distinct results.
// Part 2: the grammar is binary-ish except Rn/Ar (parens) and Y (comma): steps = tokens - #Rn - #Ar - 2*#Y - 1.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<pair<string, string>> rules;
    string line, mol;
    while (getline(in, line)) {
        if (line.empty()) continue;
        auto p = line.find(" => ");
        if (p == string::npos) { mol = line; break; }
        rules.push_back({line.substr(0, p), line.substr(p + 4)});
    }
    set<string> out;
    for (auto& [a, b] : rules)
        for (size_t i = mol.find(a); i != string::npos; i = mol.find(a, i + 1))
            out.insert(mol.substr(0, i) + b + mol.substr(i + a.size()));
    cout << out.size() << "\n";
    vector<string> tokens;
    for (char c : mol) {
        if (isupper(c)) tokens.push_back(string(1, c));
        else tokens.back() += c;
    }
    long long special = 0;
    for (auto& t : tokens) {
        if (t == "Rn" || t == "Ar") special += 1;
        else if (t == "Y") special += 2;
    }
    cout << (long long)tokens.size() - special - 1 << "\n";
}
