// Snailfish numbers as a flat list of (value, depth); explode/split act on the list, magnitude collapses deepest pairs.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

typedef vector<pair<int, int>> Num;

Num parse(const string& line) {
    Num out;
    int depth = 0;
    for (char c : line) {
        if (c == '[') depth++;
        else if (c == ']') depth--;
        else if (isdigit(c)) out.push_back({c - '0', depth});
    }
    return out;
}

void reduce(Num& n) {
    for (;;) {
        bool changed = false;
        for (size_t i = 0; i < n.size(); i++) {
            if (n[i].second > 4) {
                if (i > 0) n[i - 1].first += n[i].first;
                if (i + 2 < n.size()) n[i + 2].first += n[i + 1].first;
                n[i] = {0, n[i].second - 1};
                n.erase(n.begin() + i + 1);
                changed = true;
                break;
            }
        }
        if (changed) continue;
        for (size_t i = 0; i < n.size(); i++) {
            if (n[i].first >= 10) {
                auto [v, d] = n[i];
                n[i] = {v / 2, d + 1};
                n.insert(n.begin() + i + 1, {v - v / 2, d + 1});
                changed = true;
                break;
            }
        }
        if (!changed) return;
    }
}

Num add(const Num& a, const Num& b) {
    Num n;
    for (auto& x : a) n.push_back({x.first, x.second + 1});
    for (auto& x : b) n.push_back({x.first, x.second + 1});
    reduce(n);
    return n;
}

int magnitude(Num n) {
    while (n.size() > 1) {
        for (size_t i = 0; i + 1 < n.size(); i++) {
            if (n[i].second == n[i + 1].second) {
                n[i] = {3 * n[i].first + 2 * n[i + 1].first, n[i].second - 1};
                n.erase(n.begin() + i + 1);
                break;
            }
        }
    }
    return n[0].first;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<Num> nums;
    string line;
    while (getline(in, line))
        if (!line.empty()) nums.push_back(parse(line));
    Num total = nums[0];
    for (size_t i = 1; i < nums.size(); i++) total = add(total, nums[i]);
    cout << magnitude(total) << "\n";
    int best = 0;
    for (size_t i = 0; i < nums.size(); i++)
        for (size_t j = 0; j < nums.size(); j++)
            if (i != j) best = max(best, magnitude(add(nums[i], nums[j])));
    cout << best << "\n";
}
