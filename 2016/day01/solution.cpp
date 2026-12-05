// Walk the turns on a grid; part 2 records every visited block and stops at the first repeat.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string t;
    int x = 0, y = 0, dx = 0, dy = 1, second = -1;
    set<pair<int, int>> seen{{0, 0}};
    while (in >> t) {
        if (t.back() == ',') t.pop_back();
        if (t[0] == 'L') { int a = -dy, b = dx; dx = a; dy = b; }
        else { int a = dy, b = -dx; dx = a; dy = b; }
        int n = stoi(t.substr(1));
        for (int i = 0; i < n; i++) {
            x += dx; y += dy;
            if (second < 0) {
                if (seen.count({x, y})) second = abs(x) + abs(y);
                seen.insert({x, y});
            }
        }
    }
    printf("%d\n%d\n", abs(x) + abs(y), second);
}
