// Day 15: BFS over the maze, cloning the Intcode VM per frontier cell; part 2 floods from the oxygen system.
#include <cstdio>
#include <deque>
#include <fstream>
#include <map>
#include <set>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

// Intcode VM: run() executes until halt or until input is needed.
struct VM {
    std::vector<long long> m;
    long long ip = 0, rb = 0;
    std::deque<long long> inp;
    std::vector<long long> out;
    bool halted = false;
    explicit VM(const std::vector<long long>& prog) : m(prog) {}
    long long rd(long long a) const { return a < (long long)m.size() ? m[a] : 0; }
    void wr(long long a, long long x) {
        if (a >= (long long)m.size()) m.resize(a + 16, 0);
        m[a] = x;
    }
    long long addr(int i) const {
        long long d = 1;
        for (int k = 0; k < i + 1; k++) d *= 10;
        long long mode = rd(ip) / d % 10, x = rd(ip + i);
        return mode == 0 ? x : mode == 1 ? ip + i : rb + x;
    }
    long long arg(int i) const { return rd(addr(i)); }
    void run() {
        for (;;) {
            long long op = rd(ip) % 100;
            switch (op) {
                case 99: halted = true; return;
                case 1: wr(addr(3), arg(1) + arg(2)); ip += 4; break;
                case 2: wr(addr(3), arg(1) * arg(2)); ip += 4; break;
                case 3:
                    if (inp.empty()) return;
                    wr(addr(1), inp.front()); inp.pop_front(); ip += 2; break;
                case 4: out.push_back(arg(1)); ip += 2; break;
                case 5: ip = arg(1) != 0 ? arg(2) : ip + 3; break;
                case 6: ip = arg(1) == 0 ? arg(2) : ip + 3; break;
                case 7: wr(addr(3), arg(1) < arg(2)); ip += 4; break;
                case 8: wr(addr(3), arg(1) == arg(2)); ip += 4; break;
                case 9: rb += arg(1); ip += 2; break;
                default: throw std::runtime_error("bad opcode " + std::to_string(op));
            }
        }
    }
};

typedef std::pair<int, int> pt;
const int DIRS[4][3] = {{1, 0, -1}, {2, 0, 1}, {3, -1, 0}, {4, 1, 0}};

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string tok;
    std::vector<long long> prog;
    while (std::getline(f, tok, ',')) prog.push_back(std::stoll(tok));
    std::map<pt, int> dist{{{0, 0}, 0}};
    std::set<pt> open{{0, 0}};
    pt oxygen{0, 0};
    std::vector<std::pair<pt, VM>> queue;
    queue.push_back({{0, 0}, VM(prog)});
    for (size_t h = 0; h < queue.size(); h++) {
        pt p = queue[h].first;
        VM vm = queue[h].second;
        for (auto& d : DIRS) {
            pt np{p.first + d[1], p.second + d[2]};
            if (dist.count(np)) continue;
            VM v = vm;
            v.inp.push_back(d[0]);
            v.out.clear();
            v.run();
            long long r = v.out[0];
            if (r == 0) { dist[np] = -1; continue; }
            dist[np] = dist[p] + 1;
            open.insert(np);
            if (r == 2) oxygen = np;
            queue.push_back({np, v});
        }
    }
    printf("%d\n", dist[oxygen]);

    std::map<pt, int> seen{{oxygen, 0}};
    std::vector<pt> q{oxygen};
    int best = 0;
    for (size_t h = 0; h < q.size(); h++) {
        pt p = q[h];
        if (seen[p] > best) best = seen[p];
        for (auto& d : DIRS) {
            pt n{p.first + d[1], p.second + d[2]};
            if (open.count(n) && !seen.count(n)) { seen[n] = seen[p] + 1; q.push_back(n); }
        }
    }
    printf("%d\n", best);
}
