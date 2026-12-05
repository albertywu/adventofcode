// Two LCG generators (mod 2^31-1); part 2 filters A to multiples of 4 and B to multiples of 8.
#include <cstdint>
#include <fstream>
#include <iostream>
using namespace std;

const uint64_t M = 2147483647;

int judge(uint64_t a, uint64_t b, int pairs, uint64_t ma, uint64_t mb) {
    int count = 0;
    for (int i = 0; i < pairs; i++) {
        do { a = a * 16807 % M; } while (a & ma);
        do { b = b * 48271 % M; } while (b & mb);
        if ((a & 0xFFFF) == (b & 0xFFFF)) count++;
    }
    return count;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string w;
    uint64_t v[2];
    int n = 0;
    while (in >> w && n < 2) {
        if (isdigit((unsigned char)w[0])) v[n++] = stoull(w);
    }
    cout << judge(v[0], v[1], 40000000, 0, 0) << "\n";
    cout << judge(v[0], v[1], 5000000, 3, 7) << "\n";
}
