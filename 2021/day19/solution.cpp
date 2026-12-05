// Align scanners to scanner 0: for each of the 24 rotations, vote on translation offsets; >= 12 votes = match.
#include <algorithm>
#include <array>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <set>
#include <string>
#include <vector>
using namespace std;

typedef array<int, 3> P;
struct Rot { array<int, 3> perm, sign; };

vector<Rot> rotations() {
    array<int, 3> perm = {0, 1, 2};
    vector<Rot> out;
    do {
        int parity = 0;
        for (int i = 0; i < 3; i++)
            for (int j = i + 1; j < 3; j++) parity += perm[i] > perm[j];
        for (int m = 0; m < 8; m++) {
            array<int, 3> sign;
            int neg = 0;
            for (int b = 0; b < 3; b++) {
                sign[b] = (m >> b & 1) ? -1 : 1;
                neg += sign[b] < 0;
            }
            if ((parity + neg) % 2 == 0) out.push_back({perm, sign});
        }
    } while (next_permutation(perm.begin(), perm.end()));
    return out;
}

P apply(const Rot& r, const P& p) {
    P q;
    for (int i = 0; i < 3; i++) q[i] = r.sign[i] * p[r.perm[i]];
    return q;
}

bool align(const vector<Rot>& rots, const vector<P>& known, const vector<P>& beacons, P& offOut, vector<P>& worldOut) {
    for (auto& r : rots) {
        vector<P> rotated;
        for (auto& p : beacons) rotated.push_back(apply(r, p));
        map<P, int> votes;
        for (auto& k : known)
            for (auto& p : rotated) {
                P off = {k[0] - p[0], k[1] - p[1], k[2] - p[2]};
                if (++votes[off] >= 12) {
                    worldOut.clear();
                    for (auto& q : rotated) worldOut.push_back({q[0] + off[0], q[1] + off[1], q[2] + off[2]});
                    offOut = off;
                    return true;
                }
            }
    }
    return false;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<vector<P>> scanners;
    string line;
    while (getline(in, line)) {
        if (line.empty()) continue;
        if (line.rfind("---", 0) == 0) { scanners.emplace_back(); continue; }
        P p;
        sscanf(line.c_str(), "%d,%d,%d", &p[0], &p[1], &p[2]);
        scanners.back().push_back(p);
    }
    auto rots = rotations();
    map<int, P> placed;
    placed[0] = {0, 0, 0};
    set<P> beacons(scanners[0].begin(), scanners[0].end());
    vector<int> pending = {0};
    while (!pending.empty()) {
        int base = pending.back();
        pending.pop_back();
        for (size_t i = 0; i < scanners.size(); i++) {
            if (placed.count(i)) continue;
            P off;
            vector<P> world;
            if (align(rots, scanners[base], scanners[i], off, world)) {
                placed[i] = off;
                beacons.insert(world.begin(), world.end());
                scanners[i] = world;
                pending.push_back(i);
            }
        }
    }
    cout << beacons.size() << "\n";
    int best = 0;
    for (auto& [a, p] : placed)
        for (auto& [b, q] : placed) best = max(best, abs(p[0] - q[0]) + abs(p[1] - q[1]) + abs(p[2] - q[2]));
    cout << best << "\n";
}
