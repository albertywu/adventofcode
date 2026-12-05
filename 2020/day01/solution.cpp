// Day 1: find 2 / 3 entries summing to 2020 and multiply them (set lookup).
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<long long> nums;
    set<long long> s;
    long long n;
    while (in >> n) { nums.push_back(n); s.insert(n); }
    long long p1 = 0, p2 = 0;
    for (long long a : nums) {
        if (!p1 && s.count(2020 - a)) p1 = a * (2020 - a);
        for (long long b : nums)
            if (!p2 && s.count(2020 - a - b)) p2 = a * b * (2020 - a - b);
    }
    printf("%lld\n%lld\n", p1, p2);
}
