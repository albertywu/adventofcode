// Row-by-row beam simulation with timeline counts per column: splits counted for p1, total timelines for p2.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> rows;
    string l;
    while (in >> l) rows.push_back(l);
    int W = rows[0].size();
    vector<unsigned long long> beams(W, 0);
    beams[rows[0].find('S')] = 1;
    int splits = 0;
    for (size_t r = 1; r < rows.size(); r++) {
        vector<unsigned long long> nxt(W, 0);
        for (int x = 0; x < W; x++) {
            auto c = beams[x];
            if (!c) continue;
            if (rows[r][x] == '^') {
                splits++;
                if (x > 0) nxt[x - 1] += c;
                if (x + 1 < W) nxt[x + 1] += c;
            } else nxt[x] += c;
        }
        beams = nxt;
    }
    unsigned long long total = 0;
    for (auto c : beams) total += c;
    printf("%d\n%llu\n", splits, total);
}
