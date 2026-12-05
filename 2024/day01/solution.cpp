// Day 1: sort both columns and pair them (part 1); weight left values by occurrences in right (part 2).
#include <bits/stdc++.h>
using namespace std;
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<long long> a, b;
    long long x, y;
    while (f >> x >> y) { a.push_back(x); b.push_back(y); }
    sort(a.begin(), a.end()); sort(b.begin(), b.end());
    map<long long, long long> c;
    for (auto v : b) c[v]++;
    long long p1 = 0, p2 = 0;
    for (size_t i = 0; i < a.size(); i++) { p1 += llabs(a[i] - b[i]); p2 += a[i] * c[a[i]]; }
    printf("%lld\n%lld\n", p1, p2);
}
