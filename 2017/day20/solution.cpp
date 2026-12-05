// Simulate enough ticks for the swarm to settle; part 1 = closest particle at the end, part 2 = survivors after collisions.
#include <array>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>
using namespace std;
using P = array<long long, 9>;

static void step(P &p) {
    p[3] += p[6]; p[4] += p[7]; p[5] += p[8];
    p[0] += p[3]; p[1] += p[4]; p[2] += p[5];
}
static long long dist(const P &p) { return llabs(p[0]) + llabs(p[1]) + llabs(p[2]); }

int main(int argc, char **argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<P> ps;
    string l;
    while (getline(in, l)) {
        P p{};
        int n = 0;
        for (size_t i = 0; i < l.size();) {
            if (isdigit(l[i]) || (l[i] == '-' && i + 1 < l.size() && isdigit(l[i + 1]))) {
                size_t j = i + 1;
                while (j < l.size() && isdigit(l[j])) j++;
                p[n++] = stoll(l.substr(i, j - i));
                i = j;
            } else i++;
        }
        if (n == 9) ps.push_back(p);
    }
    const int ticks = 1000;
    auto a = ps;
    for (int t = 0; t < ticks; t++) for (auto &p : a) step(p);
    size_t best = 0;
    for (size_t i = 0; i < a.size(); i++) if (dist(a[i]) < dist(a[best])) best = i;
    cout << best << "\n";
    auto b = ps;
    for (int t = 0; t < ticks; t++) {
        map<array<long long, 3>, int> seen;
        for (auto &p : b) seen[{p[0], p[1], p[2]}]++;
        vector<P> nb;
        for (auto &p : b) if (seen[{p[0], p[1], p[2]}] == 1) nb.push_back(p);
        b = nb;
        for (auto &p : b) step(p);
    }
    cout << b.size() << "\n";
}
