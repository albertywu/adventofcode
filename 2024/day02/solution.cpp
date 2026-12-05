// Day 2: a report is safe if strictly monotone with steps of 1-3; part 2 tries removing each level.
#include <bits/stdc++.h>
using namespace std;
bool safe(const vector<int>& r) {
    bool inc = true, dec = true;
    for (size_t i = 1; i < r.size(); i++) {
        int d = r[i] - r[i - 1];
        if (d < 1 || d > 3) inc = false;
        if (d > -1 || d < -3) dec = false;
    }
    return inc || dec;
}
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    int p1 = 0, p2 = 0;
    while (getline(f, line)) {
        istringstream ss(line);
        vector<int> r;
        int x;
        while (ss >> x) r.push_back(x);
        if (r.empty()) continue;
        if (safe(r)) p1++;
        for (size_t i = 0; i < r.size(); i++) {
            auto t = r;
            t.erase(t.begin() + i);
            if (safe(t)) { p2++; break; }
        }
    }
    printf("%d\n%d\n", p1, p2);
}
