// Memory game: vector of last-spoken turn per number; run to turn 2020 and 30000000.
#include <bits/stdc++.h>
using namespace std;
vector<int> nums;
int play(int n) {
    vector<int> last(n, 0);
    for (size_t i = 0; i + 1 < nums.size(); i++) last[nums[i]] = i + 1;
    int cur = nums.back();
    for (int t = nums.size(); t < n; t++) {
        int nxt = last[cur] ? t - last[cur] : 0;
        last[cur] = t;
        cur = nxt;
    }
    return cur;
}
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string tok;
    while (getline(in, tok, ',')) nums.push_back(stoi(tok));
    printf("%d\n%d\n", play(2020), play(30000000));
}
