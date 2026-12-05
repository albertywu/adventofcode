// Stack-based reaction (adjacent same letter, opposite case). Part 2: try removing each letter type.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
using namespace std;

size_t react(const string& s, char skip) {
    string st;
    for (char c : s) {
        if (skip && (c | 0x20) == skip) continue;
        if (!st.empty() && st.back() != c && (st.back() | 0x20) == (c | 0x20)) st.pop_back();
        else st.push_back(c);
    }
    return st.size();
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string s;
    in >> s;
    cout << react(s, 0) << "\n";
    size_t best = s.size();
    for (char t = 'a'; t <= 'z'; t++) best = min(best, react(s, t));
    cout << best << "\n";
}
