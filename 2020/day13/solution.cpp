// Part 1: min wait over buses. Part 2: sieve - extend timestamp by the running lcm until each bus lines up.
#include <bits/stdc++.h>
using namespace std;
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l1, l2;
    getline(in, l1);
    getline(in, l2);
    long long t0 = stoll(l1);
    vector<pair<long long, long long>> buses;
    stringstream ss(l2);
    string f;
    for (int i = 0; getline(ss, f, ','); i++)
        if (f != "x") buses.push_back({i, stoll(f)});
    long long bw = -1, bb = 0;
    for (auto& [o, b] : buses) {
        long long w = (b - t0 % b) % b;
        if (bw < 0 || w < bw) bw = w, bb = b;
    }
    printf("%lld\n", bw * bb);
    long long t = 0, step = 1;
    for (auto& [o, b] : buses) {
        while ((t + o) % b) t += step;
        step *= b;
    }
    printf("%lld\n", t);
}
