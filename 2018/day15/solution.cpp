// Direct simulation of the combat. Movement uses a BFS from the unit to find the nearest
// in-range square (ties by reading order), then BFS from that target to pick the first step.
// Part 2: raise elf attack power until the elves win without losing anyone.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

struct Unit { int p; char t; int hp; };

int W, H;
int dirs[4];
vector<bool> wallv;
string cells;

vector<int> bfs(const vector<char>& occ, int src) {
    vector<int> dist(W * H, -1);
    dist[src] = 0;
    vector<int> q = {src};
    for (size_t i = 0; i < q.size(); i++) {
        int p = q[i];
        for (int d : dirs) {
            int n = p + d;
            if (dist[n] < 0 && !wallv[n] && !occ[n]) { dist[n] = dist[p] + 1; q.push_back(n); }
        }
    }
    return dist;
}

// Returns the outcome, or -1 if abort was requested and an elf died.
long fight(int elfPower, bool abort) {
    vector<Unit> units;
    for (int i = 0; i < (int)cells.size(); i++)
        if (cells[i] == 'G' || cells[i] == 'E') units.push_back({i, cells[i], 200});
    long rounds = 0;
    for (;;) {
        sort(units.begin(), units.end(), [](const Unit& a, const Unit& b) { return a.p < b.p; });
        for (size_t ui = 0; ui < units.size(); ui++) {
            if (units[ui].hp <= 0) continue;
            char t = units[ui].t;
            bool any = false;
            for (auto& e : units) if (e.hp > 0 && e.t != t) any = true;
            if (!any) {
                long sum = 0;
                for (auto& x : units) if (x.hp > 0) sum += x.hp;
                return rounds * sum;
            }
            vector<char> occ(W * H, 0), inRange(W * H, 0);
            for (auto& x : units) {
                if (x.hp <= 0) continue;
                occ[x.p] = 1;
                if (x.t != t) for (int d : dirs) inRange[x.p + d] = 1;
            }
            int up = units[ui].p;
            if (!inRange[up]) {
                auto dist = bfs(occ, up);
                int goal = -1;
                for (int i = 0; i < W * H; i++)
                    if (inRange[i] && dist[i] > 0 && (goal < 0 || dist[i] < dist[goal])) goal = i;
                if (goal >= 0) {
                    auto back = bfs(occ, goal);
                    int step = -1;
                    for (int d : dirs) {
                        int n = up + d;
                        if (back[n] >= 0 && (step < 0 || back[n] < back[step])) step = n;
                    }
                    units[ui].p = step;
                }
            }
            up = units[ui].p;
            int target = -1;
            for (int ei = 0; ei < (int)units.size(); ei++) {
                Unit& e = units[ei];
                if (e.hp <= 0 || e.t == t) continue;
                int diff = e.p - up;
                if (diff != -W && diff != -1 && diff != 1 && diff != W) continue;
                if (target < 0 || e.hp < units[target].hp || (e.hp == units[target].hp && e.p < units[target].p)) target = ei;
            }
            if (target >= 0) {
                units[target].hp -= t == 'E' ? elfPower : 3;
                if (units[target].hp <= 0 && units[target].t == 'E' && abort) return -1;
            }
        }
        units.erase(remove_if(units.begin(), units.end(), [](const Unit& u) { return u.hp <= 0; }), units.end());
        rounds++;
    }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    vector<string> lines;
    while (getline(in, line)) if (!line.empty()) lines.push_back(line);
    H = lines.size();
    W = lines[0].size();
    int d[4] = {-W, -1, 1, W};
    copy(d, d + 4, dirs);
    for (auto& l : lines) cells += l;
    for (char c : cells) wallv.push_back(c == '#');
    cout << fight(3, false) << "\n";
    for (int power = 4;; power++) {
        long out = fight(power, true);
        if (out >= 0) { cout << out << "\n"; return 0; }
    }
}
