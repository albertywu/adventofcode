// Parse ranges + IDs; p1 counts IDs inside any range; p2 sums the size of the merged range union.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<pair<long long, long long>> ranges;
    string line;
    while (getline(in, line) && !line.empty()) {
        size_t d = line.find('-');
        ranges.push_back({stoll(line.substr(0, d)), stoll(line.substr(d + 1))});
    }
    sort(ranges.begin(), ranges.end());
    long long id, p1 = 0;
    while (in >> id)
        for (auto& [a, b] : ranges)
            if (a <= id && id <= b) { p1++; break; }
    printf("%lld\n", p1);
    long long total = 0, hi = -1;
    for (auto [a, b] : ranges) {
        a = max(a, hi + 1);
        if (b >= a) { total += b - a + 1; hi = b; }
    }
    printf("%lld\n", total);
}
