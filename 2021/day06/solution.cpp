// Keep a histogram of fish by timer (0..8); each day timer-0 fish reset to 6 and spawn an equal number of 8s.
#include <algorithm>
#include <array>
#include <fstream>
#include <iostream>
#include <string>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    array<long long, 9> t{};
    string tok;
    while (getline(f, tok, ',')) t[stoi(tok)]++;
    auto after = [&](int days) {
        auto c = t;
        for (int d = 0; d < days; d++) {
            long long z = c[0];
            rotate(c.begin(), c.begin() + 1, c.end());
            c[6] += z;
        }
        long long s = 0;
        for (auto v : c) s += v;
        return s;
    };
    cout << after(80) << "\n" << after(256) << "\n";
}
