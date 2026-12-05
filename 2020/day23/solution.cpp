// Crab Cups as a successor array (linked list by label); part 2 uses 1M cups and 10M moves.
#include <bits/stdc++.h>
using namespace std;
vector<int> digits;
vector<int> play(int n, int moves) {
    vector<int> order = digits;
    for (int i = digits.size() + 1; i <= n; i++) order.push_back(i);
    vector<int> nxt(n + 1);
    for (int i = 0; i < n; i++) nxt[order[i]] = order[(i + 1) % n];
    int cur = order[0];
    for (int m = 0; m < moves; m++) {
        int a = nxt[cur], b = nxt[a], c = nxt[b];
        nxt[cur] = nxt[c];
        int d = cur == 1 ? n : cur - 1;
        while (d == a || d == b || d == c) d = d == 1 ? n : d - 1;
        nxt[c] = nxt[d];
        nxt[d] = a;
        cur = nxt[cur];
    }
    return nxt;
}
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string s;
    in >> s;
    for (char c : s) digits.push_back(c - '0');
    auto nxt = play(digits.size(), 100);
    string out;
    for (int x = nxt[1]; x != 1; x = nxt[x]) out += to_string(x);
    printf("%s\n", out.c_str());
    nxt = play(1000000, 10000000);
    printf("%lld\n", (long long)nxt[1] * nxt[nxt[1]]);
}
