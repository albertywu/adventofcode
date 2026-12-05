// Day 2: parse "lo-hi c: pw"; part 1 counts letter occurrences in range, part 2 XORs two positions.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    int lo, hi, p1 = 0, p2 = 0;
    char dash, ch, colon;
    string pw;
    while (in >> lo >> dash >> hi >> ch >> colon >> pw) {
        int cnt = count(pw.begin(), pw.end(), ch);
        if (cnt >= lo && cnt <= hi) p1++;
        if ((pw[lo - 1] == ch) != (pw[hi - 1] == ch)) p2++;
    }
    printf("%d\n%d\n", p1, p2);
}
