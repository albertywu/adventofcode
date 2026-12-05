// Layer d with range r catches a packet delayed by t iff (t+d) % (2*(r-1)) == 0.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<long long> D, R, P;
    string line;
    while (getline(in, line)) {
        long long d, r;
        if (sscanf(line.c_str(), "%lld: %lld", &d, &r) == 2) {
            D.push_back(d); R.push_back(r); P.push_back(max(1LL, 2 * (r - 1)));
        }
    }
    long long p1 = 0;
    for (size_t i = 0; i < D.size(); i++) if (D[i] % P[i] == 0) p1 += D[i] * R[i];
    long long t = 0;
    for (;; t++) {
        bool ok = true;
        for (size_t i = 0; i < D.size(); i++) if ((t + D[i]) % P[i] == 0) { ok = false; break; }
        if (ok) break;
    }
    cout << p1 << "\n" << t << "\n";
}
