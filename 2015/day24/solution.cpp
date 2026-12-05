// Smallest group size first, minimise product among sum-matching combos, requiring the rest to split into the other groups.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

static bool canSplit(const vector<int>& items, int groups, int target) {
    if (groups == 1) return true;
    vector<bool> used(items.size(), false);
    function<bool(size_t, int)> rec = [&](size_t i, int s) -> bool {
        if (s == target) {
            vector<int> rest;
            for (size_t j = 0; j < items.size(); j++) if (!used[j]) rest.push_back(items[j]);
            return canSplit(rest, groups - 1, target);
        }
        if (s > target || i == items.size()) return false;
        used[i] = true;
        bool ok = rec(i + 1, s + items[i]);
        used[i] = false;
        return ok || rec(i + 1, s);
    };
    return rec(0, 0);
}

static ll solve(const vector<int>& w, int groups) {
    int target = accumulate(w.begin(), w.end(), 0) / groups;
    for (size_t k = 1; k <= w.size(); k++) {
        ll best = -1;
        vector<bool> pick(w.size(), false);
        function<void(size_t, size_t, int, ll)> rec = [&](size_t i, size_t left, int sum, ll qe) {
            if (sum > target) return;
            if (left == 0) {
                if (sum != target || (best >= 0 && qe >= best)) return;
                vector<int> rest;
                for (size_t j = 0; j < w.size(); j++) if (!pick[j]) rest.push_back(w[j]);
                if (canSplit(rest, groups - 1, target)) best = qe;
                return;
            }
            if (w.size() - i < left) return;
            pick[i] = true;
            rec(i + 1, left - 1, sum + w[i], qe * w[i]);
            pick[i] = false;
            rec(i + 1, left, sum, qe);
        };
        rec(0, k, 0, 1);
        if (best >= 0) return best;
    }
    return 0;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<int> w;
    int x;
    while (f >> x) w.push_back(x);
    printf("%lld\n%lld\n", solve(w, 3), solve(w, 4));
}
