// Cell (r,c) is the n-th code along diagonals; code = 20151125 * 252533^(n-1) mod 33554393.
#include <bits/stdc++.h>
using namespace std;
typedef unsigned long long ull;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string s((istreambuf_iterator<char>(f)), istreambuf_iterator<char>());
    vector<ull> nums;
    for (size_t i = 0; i < s.size();) {
        if (isdigit((unsigned char)s[i])) {
            ull v = 0;
            while (i < s.size() && isdigit((unsigned char)s[i])) v = v * 10 + (s[i++] - '0');
            nums.push_back(v);
        } else i++;
    }
    const ull M = 33554393;
    ull r = nums[0], c = nums[1], d = r + c - 1;
    ull e = d * (d - 1) / 2 + c - 1, b = 252533, p = 1;
    for (; e > 0; e >>= 1) {
        if (e & 1) p = p * b % M;
        b = b * b % M;
    }
    printf("%llu\n*\n", 20151125 * p % M);
}
