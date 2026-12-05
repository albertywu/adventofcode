// Part 1: sum of changes. Part 2: loop the list, track seen running sums in a set.
#include <fstream>
#include <iostream>
#include <unordered_set>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<long long> nums;
    long long n, sum = 0;
    while (in >> n) { nums.push_back(n); sum += n; }
    cout << sum << "\n";
    unordered_set<long long> seen{0};
    long long f = 0;
    for (;;) {
        for (long long d : nums) {
            f += d;
            if (!seen.insert(f).second) { cout << f << "\n"; return 0; }
        }
    }
}
