// Day 23: simulate elf proposal rounds on a set of coordinates; part 1 = empty tiles in the bounding box after
// 10 rounds, part 2 = first round in which nobody moves.
#include <bits/stdc++.h>
using namespace std;
typedef pair<int, int> P;

struct Rule { P cells[3]; P step; };
const Rule RULES[4] = {
    {{{-1, -1}, {-1, 0}, {-1, 1}}, {-1, 0}},
    {{{1, -1}, {1, 0}, {1, 1}}, {1, 0}},
    {{{-1, -1}, {0, -1}, {1, -1}}, {0, -1}},
    {{{-1, 1}, {0, 1}, {1, 1}}, {0, 1}},
};

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<P> elves;
    string line;
    for (int r = 0; getline(in, line); r++)
        for (int c = 0; c < (int)line.size(); c++)
            if (line[c] == '#') elves.push_back({r, c});
    int k = 0;
    bool moved = true;
    while (moved) {
        set<P> occ(elves.begin(), elves.end());
        vector<optional<P>> props(elves.size());
        map<P, int> count;
        for (size_t idx = 0; idx < elves.size(); idx++) {
            auto [r, c] = elves[idx];
            bool alone = true;
            for (int dr = -1; dr <= 1; dr++)
                for (int dc = -1; dc <= 1; dc++)
                    if ((dr || dc) && occ.count({r + dr, c + dc})) alone = false;
            if (alone) continue;
            for (int i = 0; i < 4; i++) {
                const Rule& rule = RULES[(k + i) % 4];
                bool free = true;
                for (auto& d : rule.cells) if (occ.count({r + d.first, c + d.second})) free = false;
                if (free) {
                    P np = {r + rule.step.first, c + rule.step.second};
                    props[idx] = np;
                    count[np]++;
                    break;
                }
            }
        }
        moved = false;
        for (size_t idx = 0; idx < elves.size(); idx++)
            if (props[idx] && count[*props[idx]] == 1) { elves[idx] = *props[idx]; moved = true; }
        k++;
        if (k == 10) {
            int minR = INT_MAX, maxR = INT_MIN, minC = INT_MAX, maxC = INT_MIN;
            for (auto& e : elves) {
                minR = min(minR, e.first); maxR = max(maxR, e.first);
                minC = min(minC, e.second); maxC = max(maxC, e.second);
            }
            printf("%d\n", (maxR - minR + 1) * (maxC - minC + 1) - (int)elves.size());
        }
    }
    printf("%d\n", k);
}
