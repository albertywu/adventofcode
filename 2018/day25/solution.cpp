// Union-find over points with Manhattan distance <= 3; answer is the number of components. Part 2: free star.
#include <bits/stdc++.h>
using namespace std;

static vector<int> parent;
static int find(int a) {
    while (parent[a] != a) { parent[a] = parent[parent[a]]; a = parent[a]; }
    return a;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<array<int, 4>> pts;
    string line;
    while (getline(in, line)) {
        if (line.find_first_not_of(" \r\t") == string::npos) continue;
        array<int, 4> p;
        sscanf(line.c_str(), "%d,%d,%d,%d", &p[0], &p[1], &p[2], &p[3]);
        pts.push_back(p);
    }
    int n = pts.size();
    parent.resize(n);
    iota(parent.begin(), parent.end(), 0);
    for (int i = 0; i < n; i++)
        for (int j = 0; j < i; j++) {
            int d = 0;
            for (int k = 0; k < 4; k++) d += abs(pts[i][k] - pts[j][k]);
            if (d <= 3) parent[find(i)] = find(j);
        }
    int c = 0;
    for (int i = 0; i < n; i++) c += find(i) == i;
    printf("%d\n*\n", c);
}
