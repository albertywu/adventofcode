// Count stones per value in a map; each blink maps counts to new values (order is irrelevant).
#include <fstream>
#include <iostream>
#include <string>
#include <unordered_map>
using namespace std;
typedef unsigned long long u64;
typedef unordered_map<u64, u64> Counts;

Counts blink(const Counts& c) {
    Counts n;
    for (auto& [v, k] : c) {
        string s = to_string(v);
        if (v == 0) n[1] += k;
        else if (s.size() % 2 == 0) {
            size_t h = s.size() / 2;
            n[stoull(s.substr(0, h))] += k;
            n[stoull(s.substr(h))] += k;
        } else n[v * 2024] += k;
    }
    return n;
}

u64 total(const Counts& c) {
    u64 t = 0;
    for (auto& [v, k] : c) t += k;
    return t;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    Counts c;
    u64 v;
    while (in >> v) c[v]++;
    for (int i = 0; i < 25; i++) c = blink(c);
    cout << total(c) << "\n";
    for (int i = 0; i < 50; i++) c = blink(c);
    cout << total(c) << "\n";
}
