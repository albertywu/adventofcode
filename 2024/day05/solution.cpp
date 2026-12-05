// Day 5: rules a|b as a set; an update is valid if sorting by the rules keeps it unchanged. Part 2 sums middles of re-sorted bad ones.
#include <bits/stdc++.h>
using namespace std;
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    set<pair<int, int>> R;
    string l;
    while (getline(f, l) && !l.empty()) {
        int a, b;
        sscanf(l.c_str(), "%d|%d", &a, &b);
        R.insert({a, b});
    }
    long long p1 = 0, p2 = 0;
    while (getline(f, l)) {
        if (l.empty()) continue;
        vector<int> u;
        stringstream ss(l);
        string t;
        while (getline(ss, t, ',')) u.push_back(stoi(t));
        auto s = u;
        sort(s.begin(), s.end(), [&](int a, int b) { return R.count({a, b}) > 0; });
        if (s == u) p1 += u[u.size() / 2]; else p2 += s[s.size() / 2];
    }
    printf("%lld\n%lld\n", p1, p2);
}
