// Part 1: sum values valid for no rule. Part 2: per-column candidate rules, resolved by repeated elimination.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
struct Rule { string name; ll r[4]; bool ok(ll v) const { return (r[0] <= v && v <= r[1]) || (r[2] <= v && v <= r[3]); } };
vector<ll> nums(const string& s) {
    vector<ll> out;
    for (size_t i = 0; i < s.size();) {
        if (isdigit(s[i])) {
            size_t j = i;
            while (j < s.size() && isdigit(s[j])) j++;
            out.push_back(stoll(s.substr(i, j - i)));
            i = j;
        } else i++;
    }
    return out;
}
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<Rule> rules;
    while (getline(in, line) && !line.empty()) {
        size_t p = line.find(": ");
        auto n = nums(line.substr(p + 2));
        rules.push_back({line.substr(0, p), {n[0], n[1], n[2], n[3]}});
    }
    getline(in, line);
    getline(in, line);
    vector<ll> mine = nums(line);
    getline(in, line);
    getline(in, line);
    vector<vector<ll>> valid;
    ll err = 0;
    while (getline(in, line) && !line.empty()) {
        auto t = nums(line);
        bool good = true;
        for (ll v : t) {
            bool any = false;
            for (auto& r : rules) any |= r.ok(v);
            if (!any) err += v, good = false;
        }
        if (good) valid.push_back(t);
    }
    printf("%lld\n", err);
    int n = rules.size();
    vector<vector<bool>> cand(n, vector<bool>(n));
    for (int c = 0; c < n; c++)
        for (int i = 0; i < n; i++) {
            bool a = true;
            for (auto& t : valid) a = a && rules[i].ok(t[c]);
            cand[c][i] = a;
        }
    vector<int> assigned(n, -1);
    for (int done = 0; done < n; done++)
        for (int c = 0; c < n; c++) {
            int k = 0, last = -1;
            for (int i = 0; i < n; i++) if (cand[c][i]) k++, last = i;
            if (k == 1 && assigned[c] < 0) {
                assigned[c] = last;
                for (int o = 0; o < n; o++) if (o != c) cand[o][last] = false;
                break;
            }
        }
    ll prod = 1;
    for (int c = 0; c < n; c++)
        if (rules[assigned[c]].name.rfind("departure", 0) == 0) prod *= mine[c];
    printf("%lld\n", prod);
}
