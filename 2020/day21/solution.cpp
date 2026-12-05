// Intersect ingredient sets per allergen; part 1 counts uses of non-candidates, part 2 resolves allergens by elimination.
#include <bits/stdc++.h>
using namespace std;
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<vector<string>> foods;
    map<string, set<string>> cand;
    while (getline(in, line)) {
        if (line.empty()) continue;
        size_t p = line.find(" (contains ");
        stringstream si(line.substr(0, p));
        vector<string> ing;
        string t;
        while (si >> t) ing.push_back(t);
        set<string> s(ing.begin(), ing.end());
        string al = line.substr(p + 11);
        al.pop_back();
        stringstream sa(al);
        while (getline(sa, t, ',')) {
            if (t[0] == ' ') t = t.substr(1);
            if (cand.count(t)) {
                set<string> inter;
                for (auto& x : cand[t]) if (s.count(x)) inter.insert(x);
                cand[t] = inter;
            } else cand[t] = s;
        }
        foods.push_back(ing);
    }
    set<string> risky;
    for (auto& [a, s] : cand) risky.insert(s.begin(), s.end());
    int count = 0;
    for (auto& f : foods) for (auto& i : f) count += !risky.count(i);
    printf("%d\n", count);
    map<string, string> res;
    while (!cand.empty()) {
        for (auto it = cand.begin(); it != cand.end(); ++it)
            if (it->second.size() == 1) {
                string ing = *it->second.begin();
                res[it->first] = ing;
                cand.erase(it);
                for (auto& [a, s] : cand) s.erase(ing);
                break;
            }
    }
    string out;
    for (auto& [a, i] : res) out += (out.empty() ? "" : ",") + i;
    printf("%s\n", out.c_str());
}
