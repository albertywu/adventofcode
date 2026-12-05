// Depth-first search over spell choices with pruning by best mana spent so far; part 2 loses 1 hp per player turn.
#include <bits/stdc++.h>
using namespace std;
struct State { int hp, mana, bh, sh, po, rc, armor; };
const int COST[5] = {53, 73, 113, 173, 229};
int bdmg, bhp, best;
void effects(State& s) {
    s.armor = 0;
    if (s.sh) { s.armor = 7; s.sh--; }
    if (s.po) { s.bh -= 3; s.po--; }
    if (s.rc) { s.mana += 101; s.rc--; }
}
void dfs(State s, int spent, bool hard) {
    if (spent >= best) return;
    if (hard && --s.hp <= 0) return;
    effects(s);
    if (s.bh <= 0) { best = spent; return; }
    for (int i = 0; i < 5; i++) {
        if (COST[i] > s.mana || (i == 2 && s.sh) || (i == 3 && s.po) || (i == 4 && s.rc)) continue;
        State t = s;
        t.mana -= COST[i];
        if (i == 0) t.bh -= 4;
        else if (i == 1) { t.bh -= 2; t.hp += 2; }
        else if (i == 2) t.sh = 6;
        else if (i == 3) t.po = 6;
        else t.rc = 5;
        int sp = spent + COST[i];
        if (t.bh > 0) {
            effects(t);
            if (t.bh > 0) {
                t.hp -= max(1, bdmg - t.armor);
                if (t.hp <= 0) continue;
            }
        }
        if (t.bh <= 0) { best = min(best, sp); continue; }
        dfs(t, sp, hard);
    }
}
int solve(bool hard) {
    best = INT_MAX;
    dfs({50, 500, bhp, 0, 0, 0, 0}, 0, hard);
    return best;
}
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line; vector<int> v;
    while (getline(f, line)) v.push_back(stoi(line.substr(line.find(':') + 1)));
    bhp = v[0]; bdmg = v[1];
    cout << solve(false) << "\n" << solve(true) << "\n";
}
