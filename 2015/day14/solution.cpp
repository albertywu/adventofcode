// Reindeer race: closed-form distance for part 1; part 2 simulates second by second awarding leaders a point.
#include <bits/stdc++.h>
using namespace std;
const int T = 2503;

static long long dist(const array<long long, 3>& d, int t) {
    long long full = t / (d[1] + d[2]), rem = t % (d[1] + d[2]);
    return d[0] * (full * d[1] + min(rem, d[1]));
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<array<long long, 3>> deer;
    string line;
    while (getline(in, line)) {
        istringstream ss(line);
        string w; vector<long long> nums;
        while (ss >> w) if (isdigit(w[0])) nums.push_back(stoll(w));
        if (nums.size() >= 3) deer.push_back({nums[0], nums[1], nums[2]});
    }
    long long best = 0;
    for (auto& d : deer) best = max(best, dist(d, T));
    cout << best << "\n";
    vector<int> pts(deer.size(), 0);
    for (int t = 1; t <= T; t++) {
        long long lead = 0;
        for (auto& d : deer) lead = max(lead, dist(d, t));
        for (size_t i = 0; i < deer.size(); i++) if (dist(deer[i], t) == lead) pts[i]++;
    }
    cout << *max_element(pts.begin(), pts.end()) << "\n";
}
