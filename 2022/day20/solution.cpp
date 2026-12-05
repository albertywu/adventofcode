// Day 20: mix a circular list by moving each original element by its value (mod n-1) in original order.
#include <bits/stdc++.h>
using namespace std;
typedef long long ll;

vector<ll> nums;

ll grove(ll key, int rounds) {
    int n = nums.size();
    vector<ll> vals(n);
    vector<int> order(n);
    for (int i = 0; i < n; i++) vals[i] = nums[i] * key, order[i] = i;
    ll m = n - 1;
    for (int r = 0; r < rounds; r++)
        for (int i = 0; i < n; i++) {
            int p = find(order.begin(), order.end(), i) - order.begin();
            order.erase(order.begin() + p);
            int np = (int)((((p + vals[i]) % m) + m) % m);
            order.insert(order.begin() + np, i);
        }
    int zero = find(nums.begin(), nums.end(), 0) - nums.begin();
    int z = find(order.begin(), order.end(), zero) - order.begin();
    ll sum = 0;
    for (int k : {1000, 2000, 3000}) sum += vals[order[(z + k) % n]];
    return sum;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    ll v;
    while (f >> v) nums.push_back(v);
    printf("%lld\n%lld\n", grove(1, 1), grove(811589153, 10));
}
