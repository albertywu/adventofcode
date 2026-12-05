// Day 2: ring of 6 colours; sum of clockwise steps, in given order and in greedy furthest-first order.
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

static int step(int pos, int c) {
    int d = ((c - pos) % 6 + 6) % 6;
    return d == 0 ? 6 : d;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string text;
    in >> text;
    vector<int> seq;
    for (char ch : text) seq.push_back(string("roygbv").find(ch));

    int pos = 0;
    long long total = 0;
    for (int c : seq) {
        int d = step(pos, c);
        total += d;
        pos = (pos + d) % 6;
    }
    cout << total << "\n";

    int left[6] = {0};
    for (int c : seq) left[c]++;
    pos = 0;
    total = 0;
    for (size_t i = 0; i < seq.size(); i++) {
        int best = 0, bd = 0;
        for (int c = 0; c < 6; c++)
            if (left[c] > 0 && step(pos, c) > bd) { best = c; bd = step(pos, c); }
        left[best]--;
        total += bd;
        pos = (pos + bd) % 6;
    }
    cout << total << "\n";
}
