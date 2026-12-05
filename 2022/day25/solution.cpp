// Day 25: convert SNAFU (balanced base 5, digits = - 0 1 2) to ints, sum, and convert the total back. Part 2 is the free star.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

const string DIGITS = "=-012";

ll fromSnafu(const string& s) {
    ll n = 0;
    for (char ch : s) n = n * 5 + (ll)DIGITS.find(ch) - 2;
    return n;
}

string toSnafu(ll n) {
    string out;
    while (n > 0) {
        out += DIGITS[(n + 2) % 5];
        n = (n + 2) / 5;
    }
    reverse(out.begin(), out.end());
    return out.empty() ? "0" : out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    ll total = 0;
    while (in >> line) total += fromSnafu(line);
    printf("%s\n*\n", toSnafu(total).c_str());
}
