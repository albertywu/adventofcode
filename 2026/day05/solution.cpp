// Day 5: BFS over microwave display values. Part 1: everything within 3 presses; part 2: closure with a 4-digit cap.
#include <fstream>
#include <iostream>
#include <iterator>
#include <set>
#include <string>
#include <vector>
using namespace std;
typedef long long ll;

static string octal(ll v) {
    string s;
    do { s.insert(s.begin(), char('0' + v % 8)); v /= 8; } while (v);
    return s;
}

static ll press(ll v, const string& b) {
    if (b == "oct") return stoll(octal(v));
    if (b == "bksp") {
        string s = to_string(v);
        s.pop_back();
        return s.empty() ? 0 : stoll(s);
    }
    if (b[0] == '*') return v * stoll(b.substr(1));
    if (b[0] == '/') return v / stoll(b.substr(1));
    size_t arrow = b.find("->");
    if (arrow != string::npos) {
        string a = b.substr(0, arrow), c = b.substr(arrow + 2), s = to_string(v), out;
        for (size_t i = 0; i < s.size();) {
            if (s.compare(i, a.size(), a) == 0) { out += c; i += a.size(); }
            else out += s[i++];
        }
        return stoll(out);
    }
    return v == 0 ? stoll(b) : stoll(to_string(v) + b);
}

static ll sum(const set<ll>& s) {
    ll t = 0;
    for (ll v : s) t += v;
    return t;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string text((istreambuf_iterator<char>(in)), istreambuf_iterator<char>());
    vector<string> buttons;
    for (size_t i = text.find('['); i != string::npos; i = text.find('[', i)) {
        size_t j = text.find(']', i);
        buttons.push_back(text.substr(i + 1, j - i - 1));
        i = j;
    }

    set<ll> seen = {0}, cur = {0};
    for (int i = 0; i < 3; i++) {
        set<ll> next;
        for (ll v : cur)
            for (auto& b : buttons) next.insert(press(v, b));
        cur = next;
        seen.insert(cur.begin(), cur.end());
    }
    cout << sum(seen) << "\n";

    seen = {0};
    vector<ll> todo = {0};
    while (!todo.empty()) {
        ll v = todo.back();
        todo.pop_back();
        for (auto& b : buttons) {
            ll w = press(v, b);
            if (w > 9999) continue;  // would exceed four digits: button does nothing
            if (seen.insert(w).second) todo.push_back(w);
        }
    }
    cout << sum(seen) << "\n";
}
