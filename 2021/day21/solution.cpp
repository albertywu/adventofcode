// Part 1: direct simulation with the deterministic die. Part 2: memoized count of universes per (pos, score) state.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <tuple>
#include <vector>
using namespace std;

typedef unsigned long long ull;
vector<int> sums;
map<tuple<int, int, int, int>, pair<ull, ull>> memo;

// Universes won by (player about to move, the other player).
pair<ull, ull> wins(int me, int other, int myScore, int otherScore) {
    auto key = make_tuple(me, other, myScore, otherScore);
    auto it = memo.find(key);
    if (it != memo.end()) return it->second;
    pair<ull, ull> total = {0, 0};
    for (int s : sums) {
        int np = (me + s - 1) % 10 + 1, ns = myScore + np;
        if (ns >= 21) total.first++;
        else {
            auto [b, a] = wins(other, np, otherScore, ns);
            total.first += a;
            total.second += b;
        }
    }
    return memo[key] = total;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<int> start;
    while (getline(in, line))
        if (!line.empty()) start.push_back(stoi(line.substr(line.find(": ") + 2)));
    int p1 = start[0], p2 = start[1];

    int pos[2] = {p1, p2}, score[2] = {0, 0}, rolls = 0, die = 0, turn = 0;
    while (score[0] < 1000 && score[1] < 1000) {
        int move = 0;
        for (int i = 0; i < 3; i++) { die = die % 100 + 1; move += die; }
        rolls += 3;
        pos[turn] = (pos[turn] + move - 1) % 10 + 1;
        score[turn] += pos[turn];
        turn ^= 1;
    }
    cout << min(score[0], score[1]) * rolls << "\n";

    for (int a = 1; a <= 3; a++)
        for (int b = 1; b <= 3; b++)
            for (int c = 1; c <= 3; c++) sums.push_back(a + b + c);
    auto w = wins(p1, p2, 0, 0);
    cout << max(w.first, w.second) << "\n";
}
