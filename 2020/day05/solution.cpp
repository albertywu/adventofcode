// Day 5: boarding pass is a 10-bit binary number (B/R = 1); part 2 is the one missing id between min and max.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    set<int> ids;
    string l;
    while (in >> l) {
        int id = 0;
        for (char c : l) id = id * 2 + (c == 'B' || c == 'R');
        ids.insert(id);
    }
    int mn = *ids.begin(), mx = *ids.rbegin();
    printf("%d\n", mx);
    for (int i = mn; i < mx; i++)
        if (!ids.count(i)) { printf("%d\n", i); break; }
}
