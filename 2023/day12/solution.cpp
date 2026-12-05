// Day 12: count arrangements per row with a memoized DP over (position, group index).
// Part 2 unfolds each row five times (joined by '?').
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;
typedef long long ll;

string s;
vector<int> groups;
vector<vector<ll>> memo;

ll f(int i, int j) {
    int n = s.size(), m = groups.size();
    if (i >= n) return j == m ? 1 : 0;
    ll& r = memo[i][j];
    if (r >= 0) return r;
    ll res = 0;
    if (s[i] != '#') res += f(i + 1, j);
    if (s[i] != '.' && j < m) {
        int g = groups[j];
        if (i + g <= n && s.substr(i, g).find('.') == string::npos && (i + g == n || s[i + g] != '#'))
            res += f(i + g + 1, j + 1);
    }
    return r = res;
}

ll count(const string& str, const vector<int>& g) {
    s = str;
    groups = g;
    memo.assign(s.size() + 1, vector<ll>(groups.size() + 1, -1));
    return f(0, 0);
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    ll p1 = 0, p2 = 0;
    while (getline(in, line)) {
        if (line.find_first_not_of(" \r\n") == string::npos) continue;
        istringstream ss(line);
        string sp, gs;
        ss >> sp >> gs;
        vector<int> g;
        stringstream gg(gs);
        string x;
        while (getline(gg, x, ',')) g.push_back(stoi(x));
        p1 += count(sp, g);
        string s5;
        vector<int> g5;
        for (int k = 0; k < 5; k++) {
            if (k) s5 += '?';
            s5 += sp;
            g5.insert(g5.end(), g.begin(), g.end());
        }
        p2 += count(s5, g5);
    }
    cout << p1 << "\n" << p2 << "\n";
}
