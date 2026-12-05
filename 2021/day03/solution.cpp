// Part 1: per-column majority bit gives gamma, its complement epsilon. Part 2: repeatedly filter rows by the
// majority (ties -> 1) / minority (ties -> 0) bit of each column until one row remains.
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

char common(const vector<string>& rs, size_t i) {
    size_t ones = 0;
    for (auto& r : rs) ones += r[i] == '1';
    return 2 * ones >= rs.size() ? '1' : '0';
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<string> rows;
    string s;
    while (f >> s) rows.push_back(s);
    size_t n = rows[0].size();
    string g;
    for (size_t i = 0; i < n; i++) g += common(rows, i);
    long long gamma = stoll(g, nullptr, 2);
    cout << gamma * (~gamma & ((1LL << n) - 1)) << "\n";

    auto rating = [&](bool keepCommon) {
        vector<string> rs = rows;
        for (size_t i = 0; i < n && rs.size() > 1; i++) {
            char c = common(rs, i);
            vector<string> next;
            for (auto& r : rs)
                if ((r[i] == c) == keepCommon) next.push_back(r);
            rs = next;
        }
        return stoll(rs[0], nullptr, 2);
    };
    cout << rating(true) * rating(false) << "\n";
}
