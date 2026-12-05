// Brute-force press time t: disc i (1-based) needs (start + t + i) % size == 0. Part 2 adds an 11-slot disc at 0.
#include <cstdio>
#include <fstream>
#include <regex>
#include <string>
#include <vector>
using namespace std;

static long long firstTime(const vector<pair<int,int>>& ds) {
    for (long long t = 0;; t++) {
        bool ok = true;
        for (size_t i = 0; i < ds.size() && ok; i++) ok = (ds[i].second + t + i + 1) % ds[i].first == 0;
        if (ok) return t;
    }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<pair<int,int>> ds;
    regex num("\\d+");
    while (getline(in, line)) {
        vector<int> v;
        for (sregex_iterator it(line.begin(), line.end(), num), e; it != e; ++it) v.push_back(stoi(it->str()));
        if (v.size() >= 4) ds.push_back({v[1], v[3]});
    }
    printf("%lld\n", firstTime(ds));
    ds.push_back({11, 0});
    printf("%lld\n", firstTime(ds));
}
