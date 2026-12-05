// Sort and merge blocked ranges; first gap is part 1, total gap size is part 2.
#include <algorithm>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<pair<long long, long long>> rs;
    long long a, b;
    char c;
    while (in >> a >> c >> b) rs.push_back({a, b});
    sort(rs.begin(), rs.end());
    long long nxt = 0, allowed = 0, first = -1;
    for (auto [lo, hi] : rs) {
        if (lo > nxt) {
            if (first < 0) first = nxt;
            allowed += lo - nxt;
        }
        nxt = max(nxt, hi + 1);
    }
    const long long MAX = 1LL << 32;
    if (nxt < MAX) {
        if (first < 0) first = nxt;
        allowed += MAX - nxt;
    }
    printf("%lld\n%lld\n", first, allowed);
}
