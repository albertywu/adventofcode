// Day 7: key = (hand type from sorted card counts, card ranks). Part 2: J is a weak joker added to the biggest group.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

ll score(const vector<pair<string, ll>>& rows, const string& order, bool joker) {
    vector<tuple<vector<int>, vector<int>, ll>> hs;
    for (auto& [h, bid] : rows) {
        map<char, int> c;
        for (char x : h) c[x]++;
        int j = 0;
        if (joker) { j = c["J"[0]]; c.erase('J'); }
        vector<int> counts = {0}, ranks;
        for (auto& [k, v] : c) counts.push_back(v);
        sort(counts.rbegin(), counts.rend());
        counts[0] += j;
        for (char x : h) ranks.push_back(order.find(x));
        hs.push_back({counts, ranks, bid});
    }
    // vector<int> comparison is lexicographic with shorter-prefix smaller; counts all end with a 0 pad so it matches
    sort(hs.begin(), hs.end());
    ll s = 0;
    for (size_t i = 0; i < hs.size(); i++) s += (i + 1) * get<2>(hs[i]);
    return s;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<pair<string, ll>> rows;
    string h; ll bid;
    while (in >> h >> bid) rows.push_back({h, bid});
    printf("%lld\n%lld\n", score(rows, "23456789TJQKA", false), score(rows, "J23456789TQKA", true));
}
