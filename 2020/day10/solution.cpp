// Day 10: sorted adapters; part 1 = (#1-diffs)*(#3-diffs); part 2 = DP count of valid chains (steps of 1..3).
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<int> a = {0};
    int v;
    while (in >> v) a.push_back(v);
    sort(a.begin(), a.end());
    a.push_back(a.back() + 3);
    int d1 = 0, d3 = 0;
    map<int, long long> ways = {{0, 1}};
    for (size_t i = 1; i < a.size(); i++) {
        int d = a[i] - a[i - 1];
        d1 += d == 1;
        d3 += d == 3;
        ways[a[i]] = ways[a[i] - 1] + ways[a[i] - 2] + ways[a[i] - 3];
    }
    printf("%d\n%lld\n", d1 * d3, ways[a.back()]);
}
