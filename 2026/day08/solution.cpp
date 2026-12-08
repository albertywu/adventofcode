// Step N appends the N letters starting at the Nth letter, reversed, so after step N the
// string has L0 + N(N+1)/2 letters. A letter at any index can be traced back to the earlier
// letter it was copied from without building the string.
#include <cmath>
#include <fstream>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>

using namespace std;
using ll = long long;

const ll SHIFT = 100000000000000LL;  // part 2 offset to the password start

string field(const string& text, const string& key) {
    auto p = text.find(key);
    if (p == string::npos) throw runtime_error("missing " + key);
    p += key.size();
    auto e = text.find('\n', p);
    string v = text.substr(p, e == string::npos ? string::npos : e - p);
    v.erase(0, v.find_first_not_of(" \t"));
    v.erase(v.find_last_not_of(" \t\r") + 1);
    return v;
}

// The letter at 0-based index i of the fully extended string.
char letter(const string& seed, ll i) {
    ll l0 = seed.size();
    while (i >= l0) {
        ll t = i - l0;
        ll n = (ll)((sqrt((double)(8 * t + 1)) - 1) / 2);  // smallest step n with n(n+1)/2 > t
        while (n * (n + 1) / 2 <= t) n++;
        while (n > 0 && (n - 1) * n / 2 > t) n--;
        ll k = t - (n - 1) * n / 2;  // offset within the n letters appended at step n
        i = (n - 1) + (n - 1 - k);   // they are letters n-1 .. 2n-2, reversed
    }
    return seed[i];
}

string password(const string& seed, ll start, ll length) {
    string out;
    for (ll j = 0; j < length; j++) out += letter(seed, start - 1 + j);
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    if (!in) throw runtime_error("cannot read input");
    stringstream ss;
    ss << in.rdbuf();
    string text = ss.str();
    string seed = field(text, "Seed:");
    ll start = stoll(field(text, "Password start:")), length = stoll(field(text, "Password length:"));
    cout << password(seed, start, length) << "\n" << password(seed, start + SHIFT, length) << "\n";
}
