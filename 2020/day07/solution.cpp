// Day 7: bag containment graph; part 1 counts ancestors of "shiny gold", part 2 counts bags inside it (memoised DFS).
#include <bits/stdc++.h>
using namespace std;

map<string, vector<pair<int, string>>> rules;
map<string, int> goldMemo;
map<string, long long> inMemo;

bool holdsGold(const string& c) {
    auto it = goldMemo.find(c);
    if (it != goldMemo.end()) return it->second;
    bool r = false;
    for (auto& [n, k] : rules[c])
        if (k == "shiny gold" || holdsGold(k)) { r = true; break; }
    return goldMemo[c] = r;
}

long long inside(const string& c) {
    auto it = inMemo.find(c);
    if (it != inMemo.end()) return it->second;
    long long s = 0;
    for (auto& [n, k] : rules[c]) s += n * (1 + inside(k));
    return inMemo[c] = s;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    regex re(R"((\d+) (\w+ \w+) bag)");
    while (getline(in, line)) {
        if (line.empty()) continue;
        string outer = line.substr(0, line.find(" bags contain"));
        rules[outer];
        for (sregex_iterator it(line.begin(), line.end(), re), e; it != e; ++it)
            rules[outer].push_back({stoi((*it)[1]), (*it)[2]});
    }
    int p1 = 0;
    vector<string> names;
    for (auto& [k, v] : rules) names.push_back(k);
    for (auto& c : names) p1 += holdsGold(c);
    printf("%d\n%lld\n", p1, inside("shiny gold"));
}
