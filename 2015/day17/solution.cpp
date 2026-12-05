// Eggnog: DP over (containers used, total liters); part 2 counts those using the fewest containers.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<int> sizes;
    int v;
    while (in >> v) sizes.push_back(v);
    const int N = 150;
    int n = sizes.size();
    vector<vector<long long>> ways(n + 1, vector<long long>(N + 1, 0));
    ways[0][0] = 1;
    for (int c : sizes)
        for (int k = n - 1; k >= 0; k--)
            for (int s = N - c; s >= 0; s--) ways[k + 1][s + c] += ways[k][s];
    long long total = 0, fewest = 0;
    for (auto& w : ways) {
        total += w[N];
        if (fewest == 0) fewest = w[N];
    }
    cout << total << "\n" << fewest << "\n";
}
