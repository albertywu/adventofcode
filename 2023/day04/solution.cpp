// Day 4: matches per card; part 1 = 2^(m-1) points, part 2 = each card wins copies of the next m cards.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<int> cards;
    while (getline(in, line)) {
        if (line.empty()) continue;
        size_t colon = line.find(':'), bar = line.find('|');
        istringstream a(line.substr(colon + 1, bar - colon - 1)), b(line.substr(bar + 1));
        set<int> win;
        int x;
        while (a >> x) win.insert(x);
        int m = 0;
        while (b >> x) m += win.count(x);
        cards.push_back(m);
    }
    long p1 = 0, p2 = 0;
    for (int m : cards) if (m) p1 += 1L << (m - 1);
    vector<long> cnt(cards.size(), 1);
    for (size_t i = 0; i < cards.size(); i++) {
        for (size_t j = i + 1; j <= i + cards[i] && j < cards.size(); j++) cnt[j] += cnt[i];
        p2 += cnt[i];
    }
    printf("%ld\n%ld\n", p1, p2);
}
