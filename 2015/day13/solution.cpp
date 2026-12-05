// Seating: brute-force all circular permutations (first person fixed); part 2 adds a neutral "me".
#include <bits/stdc++.h>
using namespace std;
typedef vector<vector<long long>> Mat;

static void rec(int n, const Mat& val, vector<bool>& used, int last, int count, long long sum, long long& top) {
    if (count == n) { top = max(top, sum + val[last][0]); return; }
    for (int i = 1; i < n; i++) {
        if (used[i]) continue;
        used[i] = true;
        rec(n, val, used, i, count + 1, sum + val[last][i], top);
        used[i] = false;
    }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    map<string, int> idx;
    auto id = [&](const string& s) { auto it = idx.find(s); if (it != idx.end()) return it->second; int k = idx.size(); idx[s] = k; return k; };
    vector<array<long long, 3>> edges;
    string line;
    while (getline(in, line)) {
        istringstream ss(line);
        vector<string> w; string t;
        while (ss >> t) w.push_back(t);
        if (w.size() < 11) continue;
        w[10].pop_back();
        long long v = stoll(w[3]);
        if (w[2] == "lose") v = -v;
        int a = id(w[0]), b = id(w[10]);
        edges.push_back({a, b, v});
    }
    int n = idx.size();
    for (int k : {n, n + 1}) {
        Mat val(k, vector<long long>(k, 0));
        for (auto& e : edges) { val[e[0]][e[1]] += e[2]; val[e[1]][e[0]] += e[2]; }
        vector<bool> used(k, false); used[0] = true;
        long long top = LLONG_MIN;
        rec(k, val, used, 0, 1, 0, top);
        cout << top << "\n";
    }
}
