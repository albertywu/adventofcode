// Count lock/key pairs whose column heights sum to at most 5 in every column. Part 2 is the free star.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<vector<string>> blocks(1);
    string line;
    while (getline(in, line)) {
        if (line.empty()) { if (!blocks.back().empty()) blocks.emplace_back(); }
        else blocks.back().push_back(line);
    }
    if (blocks.back().empty()) blocks.pop_back();
    vector<vector<int>> locks, keys;
    for (auto& rows : blocks) {
        vector<int> h(rows[0].size(), -1);
        for (auto& r : rows)
            for (size_t c = 0; c < r.size(); c++) h[c] += r[c] == '#';
        (rows[0][0] == '#' ? locks : keys).push_back(h);
    }
    int n = 0;
    for (auto& l : locks)
        for (auto& k : keys) {
            bool ok = true;
            for (size_t i = 0; i < l.size(); i++) ok &= l[i] + k[i] <= 5;
            n += ok;
        }
    cout << n << "\n*\n";
}
