// Cookies: enumerate every split of 100 teaspoons across the ingredients; part 2 requires exactly 500 calories.
#include <bits/stdc++.h>
using namespace std;
typedef array<long long, 5> V;
vector<V> ings;
long long best1 = 0, best2 = 0;

static void rec(size_t i, long long left, V tot) {
    if (i == ings.size() - 1) {
        for (int k = 0; k < 5; k++) tot[k] += left * ings[i][k];
        long long score = 1;
        for (int k = 0; k < 4; k++) score *= max(tot[k], 0LL);
        best1 = max(best1, score);
        if (tot[4] == 500) best2 = max(best2, score);
        return;
    }
    for (long long a = 0; a <= left; a++) {
        V t = tot;
        for (int k = 0; k < 5; k++) t[k] += a * ings[i][k];
        rec(i + 1, left - a, t);
    }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) {
        for (char& c : line) if (c == ',' || c == ':') c = ' ';
        istringstream ss(line);
        string w; vector<long long> nums;
        while (ss >> w) {
            char* e; long long v = strtoll(w.c_str(), &e, 10);
            if (*e == 0) nums.push_back(v);
        }
        if (nums.size() >= 5) ings.push_back({nums[0], nums[1], nums[2], nums[3], nums[4]});
    }
    rec(0, 100, V{});
    cout << best1 << "\n" << best2 << "\n";
}
