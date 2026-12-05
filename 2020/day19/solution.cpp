// Matcher returning the set of reachable end positions per rule (handles the recursive part-2 rules 8 and 11).
#include <bits/stdc++.h>
using namespace std;
struct Rule { char lit = 0; vector<vector<int>> alts; };
map<int, Rule> rules;
set<int> ends(const string& s, int r, int pos) {
    const Rule& ru = rules[r];
    set<int> out;
    if (ru.lit) {
        if (pos < (int)s.size() && s[pos] == ru.lit) out.insert(pos + 1);
        return out;
    }
    for (auto& alt : ru.alts) {
        set<int> cur = {pos};
        for (int sub : alt) {
            set<int> next;
            for (int p : cur) for (int e : ends(s, sub, p)) next.insert(e);
            cur = next;
            if (cur.empty()) break;
        }
        out.insert(cur.begin(), cur.end());
    }
    return out;
}
int count(const vector<string>& msgs) {
    int n = 0;
    for (auto& m : msgs) n += ends(m, 0, 0).count(m.size());
    return n;
}
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line) && !line.empty()) {
        size_t p = line.find(": ");
        int k = stoi(line.substr(0, p));
        string v = line.substr(p + 2);
        Rule r;
        if (v[0] == '"') r.lit = v[1];
        else {
            stringstream ss(v);
            string t;
            r.alts.push_back({});
            while (ss >> t) {
                if (t == "|") r.alts.push_back({});
                else r.alts.back().push_back(stoi(t));
            }
        }
        rules[k] = r;
    }
    vector<string> msgs;
    while (getline(in, line)) if (!line.empty()) msgs.push_back(line);
    printf("%d\n", count(msgs));
    rules[8] = Rule{0, {{42}, {42, 8}}};
    rules[11] = Rule{0, {{42, 31}, {42, 11, 31}}};
    printf("%d\n", count(msgs));
}
