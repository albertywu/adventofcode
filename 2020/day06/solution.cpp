// Day 6: per blank-line group, part 1 sums size of union of answers, part 2 size of intersection.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    int p1 = 0, p2 = 0;
    unsigned uni = 0, inter = ~0u;
    bool any = false;
    auto flush = [&]() {
        if (!any) return;
        p1 += __builtin_popcount(uni);
        p2 += __builtin_popcount(inter & ((1u << 26) - 1));
        uni = 0; inter = ~0u; any = false;
    };
    string line;
    while (getline(in, line)) {
        if (line.empty()) { flush(); continue; }
        unsigned m = 0;
        for (char c : line) m |= 1u << (c - 'a');
        uni |= m; inter &= m; any = true;
    }
    flush();
    printf("%d\n%d\n", p1, p2);
}
