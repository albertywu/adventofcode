// Day 6: count hold times h in [0,T] with h*(T-h) > D. Part 2 treats the rows as single concatenated numbers.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

ll ways(ll t, ll d) {
    ll c = 0;
    for (ll h = 0; h <= t; h++) if (h * (t - h) > d) c++;
    return c;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<vector<string>> rows;
    while (getline(in, line) && rows.size() < 2) {
        istringstream ss(line.substr(line.find(':') + 1));
        vector<string> v;
        string w;
        while (ss >> w) v.push_back(w);
        rows.push_back(v);
    }
    ll p1 = 1;
    string T, D;
    for (size_t i = 0; i < rows[0].size(); i++) {
        p1 *= ways(stoll(rows[0][i]), stoll(rows[1][i]));
        T += rows[0][i];
        D += rows[1][i];
    }
    printf("%lld\n%lld\n", p1, ways(stoll(T), stoll(D)));
}
