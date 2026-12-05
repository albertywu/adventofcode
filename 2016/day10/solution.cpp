// Simulate bots: hand out chips, any bot holding two chips fires per its low/high rule until none can.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    map<int, vector<int>> chips;
    map<int, array<pair<bool, int>, 2>> rules;
    map<int, int> out;
    string l;
    while (getline(f, l)) {
        istringstream s(l);
        vector<string> w;
        string t;
        while (s >> t) w.push_back(t);
        if (w.empty()) continue;
        if (w[0] == "value") chips[stoi(w[5])].push_back(stoi(w[1]));
        else rules[stoi(w[1])] = {{{w[5] == "output", stoi(w[6])}, {w[10] == "output", stoi(w[11])}}};
    }
    vector<int> stack;
    for (auto& [b, c] : chips) if (c.size() == 2) stack.push_back(b);
    int p1 = -1;
    while (!stack.empty()) {
        int b = stack.back(); stack.pop_back();
        int lo = min(chips[b][0], chips[b][1]), hi = max(chips[b][0], chips[b][1]);
        chips[b].clear();
        if (lo == 17 && hi == 61) p1 = b;
        auto r = rules[b];
        int vals[2] = {lo, hi};
        for (int i = 0; i < 2; i++) {
            if (r[i].first) out[r[i].second] = vals[i];
            else {
                auto& c = chips[r[i].second];
                c.push_back(vals[i]);
                if (c.size() == 2) stack.push_back(r[i].second);
            }
        }
    }
    printf("%d\n%d\n", p1, out[0] * out[1] * out[2]);
}
