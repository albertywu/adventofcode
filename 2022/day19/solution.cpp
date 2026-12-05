// Day 19: DFS over "which robot to build next" (skipping idle minutes), capping robot counts at the max useful
// per resource and pruning with an optimistic geode bound.
#include <bits/stdc++.h>
using namespace std;

int cdiv(int a, int b) { return a <= 0 ? 0 : (a + b - 1) / b; }

struct Solver {
    int oreO, clayO, obsO, obsC, geoO, geoB, maxOre, best = 0;
    void dfs(int t, int ore, int clay, int obs, int rOre, int rClay, int rObs, int geodes) {
        if (geodes > best) best = geodes;
        if (geodes + t * (t - 1) / 2 <= best) return;
        if (rObs > 0) {
            int w = max(cdiv(geoO - ore, rOre), cdiv(geoB - obs, rObs)) + 1;
            if (w < t) dfs(t - w, ore + rOre * w - geoO, clay + rClay * w, obs + rObs * w - geoB, rOre, rClay, rObs, geodes + t - w);
        }
        if (rClay > 0 && rObs < obsC) {
            int w = max(cdiv(obsO - ore, rOre), cdiv(obsC - clay, rClay)) + 1;
            if (w < t - 1) dfs(t - w, ore + rOre * w - obsO, clay + rClay * w - obsC, obs + rObs * w, rOre, rClay, rObs + 1, geodes);
        }
        if (rClay < obsC) {
            int w = cdiv(clayO - ore, rOre) + 1;
            if (w < t - 2) dfs(t - w, ore + rOre * w - clayO, clay + rClay * w, obs + rObs * w, rOre, rClay + 1, rObs, geodes);
        }
        if (rOre < maxOre) {
            int w = cdiv(oreO - ore, rOre) + 1;
            if (w < t - 1) dfs(t - w, ore + rOre * w - oreO, clay + rClay * w, obs + rObs * w, rOre + 1, rClay, rObs, geodes);
        }
    }
};

int solve(const vector<int>& v, int minutes) {
    Solver s{v[1], v[2], v[3], v[4], v[5], v[6], max({v[1], v[2], v[3], v[5]})};
    s.dfs(minutes, 0, 0, 0, 1, 0, 0, 0);
    return s.best;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    stringstream buf;
    buf << f.rdbuf();
    string text = buf.str();
    vector<vector<int>> bps;
    size_t pos = text.find("Blueprint");
    while (pos != string::npos) {
        size_t next = text.find("Blueprint", pos + 1);
        string chunk = text.substr(pos + 9, next == string::npos ? string::npos : next - pos - 9);
        vector<int> v;
        for (size_t i = 0; i < chunk.size(); i++)
            if (isdigit(chunk[i])) {
                int n = 0;
                while (i < chunk.size() && isdigit(chunk[i])) n = n * 10 + (chunk[i++] - '0');
                v.push_back(n);
            }
        bps.push_back(v);
        pos = next;
    }
    int p1 = 0;
    for (auto& bp : bps) p1 += bp[0] * solve(bp, 24);
    long long p2 = 1;
    for (size_t i = 0; i < 3 && i < bps.size(); i++) p2 *= solve(bps[i], 32);
    printf("%d\n%lld\n", p1, p2);
}
