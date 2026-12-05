// Try every target position; cost is |d| (part 1) or d(d+1)/2 (part 2). Brute force is fast enough.
#include <algorithm>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<long long> xs;
    string tok;
    while (getline(f, tok, ',')) xs.push_back(stoll(tok));
    long long lo = *min_element(xs.begin(), xs.end()), hi = *max_element(xs.begin(), xs.end());
    long long best1 = 1LL << 62, best2 = 1LL << 62;
    for (long long p = lo; p <= hi; p++) {
        long long c1 = 0, c2 = 0;
        for (long long x : xs) {
            long long d = llabs(x - p);
            c1 += d;
            c2 += d * (d + 1) / 2;
        }
        best1 = min(best1, c1);
        best2 = min(best2, c2);
    }
    cout << best1 << "\n" << best2 << "\n";
}
