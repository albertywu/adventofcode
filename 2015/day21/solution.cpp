// Enumerate all equipment loadouts; min cost that wins (part 1), max cost that loses (part 2).
#include <bits/stdc++.h>
using namespace std;
int ceil_div(int a, int b) { return (a + b - 1) / b; }
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string text((istreambuf_iterator<char>(f)), {});
    vector<int> v;
    for (size_t i = 0; i < text.size();) {
        if (isdigit(text[i])) { size_t j = i; while (j < text.size() && isdigit(text[j])) j++; v.push_back(stoi(text.substr(i, j - i))); i = j; }
        else i++;
    }
    int bh = v[0], bd = v[1], ba = v[2];
    int W[5][3] = {{8,4,0},{10,5,0},{25,6,0},{40,7,0},{74,8,0}};
    int A[6][3] = {{0,0,0},{13,0,1},{31,0,2},{53,0,3},{75,0,4},{102,0,5}};
    int R[6][3] = {{25,1,0},{50,2,0},{100,3,0},{20,0,1},{40,0,2},{80,0,3}};
    int best = INT_MAX, worst = 0;
    for (auto& w : W) for (auto& a : A) for (int m = 0; m < 64; m++) {
        if (__builtin_popcount(m) > 2) continue;
        int t[3] = {w[0] + a[0], w[1] + a[1], w[2] + a[2]};
        for (int i = 0; i < 6; i++) if (m >> i & 1) for (int k = 0; k < 3; k++) t[k] += R[i][k];
        int pt = ceil_div(bh, max(1, t[1] - ba));
        int bt = ceil_div(100, max(1, bd - t[2]));
        if (pt <= bt) best = min(best, t[0]); else worst = max(worst, t[0]);
    }
    cout << best << "\n" << worst << "\n";
}
