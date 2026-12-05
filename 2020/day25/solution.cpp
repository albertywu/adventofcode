// Discrete log of the card key by repeated multiplication (subject 7, mod 20201227), then transform the door key. Part 2 is the free star.
#include <bits/stdc++.h>
using namespace std;
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    long long card, door, m = 20201227;
    in >> card >> door;
    long long v = 1, loops = 0;
    while (v != card) v = v * 7 % m, loops++;
    long long key = 1;
    for (long long i = 0; i < loops; i++) key = key * door % m;
    printf("%lld\n*\n", key);
}
