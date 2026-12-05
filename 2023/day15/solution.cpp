// Day 15: HASH algorithm; part 2 simulates 256 boxes of lenses (ordered vectors) and sums focusing power.
#include <bits/stdc++.h>
using namespace std;

int hsh(const string& s) {
    int v = 0;
    for (unsigned char c : s) v = (v + c) * 17 % 256;
    return v;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string data, step;
    getline(in, data);
    while (!data.empty() && isspace((unsigned char)data.back())) data.pop_back();
    stringstream ss(data);
    vector<vector<pair<string, int>>> boxes(256);
    long p1 = 0, p2 = 0;
    while (getline(ss, step, ',')) {
        p1 += hsh(step);
        if (step.back() == '-') {
            string label = step.substr(0, step.size() - 1);
            auto& bx = boxes[hsh(label)];
            bx.erase(remove_if(bx.begin(), bx.end(), [&](auto& l) { return l.first == label; }), bx.end());
        } else {
            size_t eq = step.find('=');
            string label = step.substr(0, eq);
            int f = stoi(step.substr(eq + 1));
            auto& bx = boxes[hsh(label)];
            auto it = find_if(bx.begin(), bx.end(), [&](auto& l) { return l.first == label; });
            if (it != bx.end()) it->second = f; else bx.push_back({label, f});
        }
    }
    for (int b = 0; b < 256; b++)
        for (size_t i = 0; i < boxes[b].size(); i++) p2 += (long)(b + 1) * (i + 1) * boxes[b][i].second;
    printf("%ld\n%ld\n", p1, p2);
}
