// Simulate the dial mod 100; part 1 counts rests at 0, part 2 counts every click that hits 0.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    long long pos = 50, p1 = 0, p2 = 0;
    while (in >> line) {
        long long n = stoll(line.substr(1));
        bool right = line[0] == 'R';
        long long first = right ? (100 - pos) % 100 : pos;
        if (first == 0) first = 100;
        if (n >= first) p2 += 1 + (n - first) / 100;
        pos = (((pos + (right ? n : -n)) % 100) + 100) % 100;
        if (pos == 0) p1++;
    }
    printf("%lld\n%lld\n", p1, p2);
}
