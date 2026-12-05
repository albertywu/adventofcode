// Sort records, build per-guard minute histograms of sleep, then pick by total sleep (1) and by peak minute (2).
#include <algorithm>
#include <array>
#include <fstream>
#include <iostream>
#include <map>
#include <numeric>
#include <string>
#include <vector>
using namespace std;

template <class F>
int best(map<int, array<int, 60>>& hist, F score) {
    int bg = -1, bs = -1;
    for (auto& [g, h] : hist) {
        int s = score(h);
        if (s > bs) { bs = s; bg = g; }
    }
    auto& h = hist[bg];
    return bg * int(max_element(h.begin(), h.end()) - h.begin());
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines;
    string l;
    while (getline(in, l)) if (!l.empty()) lines.push_back(l);
    sort(lines.begin(), lines.end());
    map<int, array<int, 60>> hist;
    int guard = 0, start = 0;
    for (auto& l : lines) {
        int minute = stoi(l.substr(15, 2));
        auto p = l.find('#');
        if (p != string::npos) {
            guard = stoi(l.substr(p + 1));
            if (!hist.count(guard)) hist[guard].fill(0);
        } else if (l.find("falls") != string::npos) {
            start = minute;
        } else {
            for (int m = start; m < minute; m++) hist[guard][m]++;
        }
    }
    cout << best(hist, [](auto& h) { return accumulate(h.begin(), h.end(), 0); }) << "\n";
    cout << best(hist, [](auto& h) { return *max_element(h.begin(), h.end()); }) << "\n";
}
