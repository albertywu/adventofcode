// Recursive parse of the tree: returns (metadata sum, node value) for each node.
#include <fstream>
#include <iostream>
#include <utility>
#include <vector>
using namespace std;

vector<int> nums;
size_t pos = 0;

pair<long long, long long> parse() {
    int nc = nums[pos], nm = nums[pos + 1];
    pos += 2;
    vector<long long> kids;
    long long total = 0, msum = 0, value = 0;
    for (int k = 0; k < nc; k++) {
        auto [s, v] = parse();
        total += s;
        kids.push_back(v);
    }
    for (int k = 0; k < nm; k++) {
        int m = nums[pos++];
        msum += m;
        if (m >= 1 && m <= nc) value += kids[m - 1];
    }
    total += msum;
    return {total, nc == 0 ? msum : value};
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    int n;
    while (in >> n) nums.push_back(n);
    auto [t, v] = parse();
    cout << t << "\n" << v << "\n";
}
