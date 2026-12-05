// Apply the scramble ops directly; part 2 finds the unscrambled password by trying all permutations.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

vector<vector<string>> ops;

string scramble(string s) {
    int n = s.size();
    for (auto& o : ops) {
        auto num = [&](int i) { return stoi(o[i]); };
        auto rot_right = [&](int k) {
            k = ((k % n) + n) % n;
            rotate(s.rbegin(), s.rbegin() + k, s.rend());
        };
        if (o[0] == "swap" && o[1] == "position") swap(s[num(2)], s[num(5)]);
        else if (o[0] == "swap") swap(s[s.find(o[2][0])], s[s.find(o[5][0])]);
        else if (o[0] == "rotate" && o[1] == "left") rot_right(-num(2));
        else if (o[0] == "rotate" && o[1] == "right") rot_right(num(2));
        else if (o[0] == "rotate") {
            int i = s.find(o[6][0]);
            rot_right(1 + i + (i >= 4 ? 1 : 0));
        } else if (o[0] == "reverse") reverse(s.begin() + num(2), s.begin() + num(4) + 1);
        else {
            char c = s[num(2)];
            s.erase(num(2), 1);
            s.insert(s.begin() + num(5), c);
        }
    }
    return s;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) {
        if (line.empty()) continue;
        istringstream ss(line);
        vector<string> w;
        string t;
        while (ss >> t) w.push_back(t);
        ops.push_back(w);
    }
    cout << scramble("abcdefgh") << "\n";
    string p = "abcdefgh";
    do {
        if (scramble(p) == "fbgdceah") break;
    } while (next_permutation(p.begin(), p.end()));
    cout << p << "\n";
}
