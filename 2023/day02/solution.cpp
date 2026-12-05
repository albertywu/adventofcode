// Day 2: per game take the max of each colour seen; part 1 checks against 12/13/14, part 2 sums the products.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    long p1 = 0, p2 = 0;
    while (getline(in, line)) {
        if (line.empty()) continue;
        for (char& c : line) if (c == ':' || c == ';' || c == ',') c = ' ';
        istringstream ss(line);
        string w; int id;
        ss >> w >> id;
        map<string, int> mx;
        int n; string col;
        while (ss >> n >> col) mx[col] = max(mx[col], n);
        if (mx["red"] <= 12 && mx["green"] <= 13 && mx["blue"] <= 14) p1 += id;
        p2 += (long)mx["red"] * mx["green"] * mx["blue"];
    }
    printf("%ld\n%ld\n", p1, p2);
}
