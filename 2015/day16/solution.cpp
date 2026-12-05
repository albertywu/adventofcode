// Aunt Sue: filter by the known readings; part 2 uses ">" for cats/trees and "<" for pomeranians/goldfish.
#include <bits/stdc++.h>
using namespace std;
map<string, int> T = {{"children", 3}, {"cats", 7}, {"samoyeds", 2}, {"pomeranians", 3}, {"akitas", 0},
                      {"vizslas", 0}, {"goldfish", 5}, {"trees", 3}, {"cars", 2}, {"perfumes", 1}};

static bool ok(const string& k, int v, bool part2) {
    if (part2 && (k == "cats" || k == "trees")) return v > T[k];
    if (part2 && (k == "pomeranians" || k == "goldfish")) return v < T[k];
    return v == T[k];
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<pair<int, vector<pair<string, int>>>> sues;
    string line;
    regex head(R"(^Sue (\d+): (.*))"), pair_re(R"((\w+): (\d+))");
    while (getline(in, line)) {
        smatch m;
        if (!regex_match(line, m, head)) continue;
        string rest = m[2];
        vector<pair<string, int>> props;
        for (sregex_iterator it(rest.begin(), rest.end(), pair_re), end; it != end; ++it)
            props.push_back({(*it)[1], stoi((*it)[2])});
        sues.push_back({stoi(m[1]), props});
    }
    for (bool part2 : {false, true}) {
        for (auto& [id, props] : sues) {
            bool good = all_of(props.begin(), props.end(), [&](auto& p) { return ok(p.first, p.second, part2); });
            if (good) { cout << id << "\n"; break; }
        }
    }
}
