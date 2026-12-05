// Pipes: connected components via DFS. p1 = size of component of program 0, p2 = number of components.
#include <bits/stdc++.h>
using namespace std;

map<int, vector<int>> g;
set<int> seen;

int comp(int s) {
    vector<int> st{s};
    seen.insert(s);
    int n = 0;
    while (!st.empty()) {
        int x = st.back(); st.pop_back(); n++;
        for (int y : g[x]) if (seen.insert(y).second) st.push_back(y);
    }
    return n;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(f, line)) {
        vector<int> nums;
        for (size_t i = 0; i < line.size();) {
            if (isdigit((unsigned char)line[i])) {
                size_t j = i;
                while (j < line.size() && isdigit((unsigned char)line[j])) j++;
                nums.push_back(stoi(line.substr(i, j - i)));
                i = j;
            } else i++;
        }
        if (!nums.empty()) g[nums[0]] = vector<int>(nums.begin() + 1, nums.end());
    }
    printf("%d\n", comp(0));
    int groups = 1;
    for (auto& [k, v] : g) if (!seen.count(k)) { comp(k); groups++; }
    printf("%d\n", groups);
}
