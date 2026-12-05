// DP over prefixes: ways[i] = number of ways to tile design[:i]; part 1 counts ways > 0, part 2 sums ways.
#include <bits/stdc++.h>
using namespace std;
typedef unsigned long long ull;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    getline(f, line);
    vector<string> towels;
    {
        stringstream ss(line);
        string t;
        while (getline(ss, t, ',')) {
            size_t b = t.find_first_not_of(' ');
            towels.push_back(t.substr(b));
        }
    }
    int p1 = 0;
    ull p2 = 0;
    while (getline(f, line)) {
        if (line.empty()) continue;
        vector<ull> w(line.size() + 1, 0);
        w[0] = 1;
        for (size_t i = 1; i <= line.size(); i++)
            for (auto& t : towels)
                if (t.size() <= i && line.compare(i - t.size(), t.size(), t) == 0) w[i] += w[i - t.size()];
        if (w[line.size()]) p1++;
        p2 += w[line.size()];
    }
    printf("%d\n%llu\n", p1, p2);
}
