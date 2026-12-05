// Day 17: read the camera view for intersections; trace the scaffold path as L/R/n tokens, split it into
// main + A/B/C routines (<= 20 chars each) by DFS, and feed them to the robot (memory[0] = 2).
#include <cstdio>
#include <deque>
#include <fstream>
#include <sstream>
#include <stdexcept>
#include <string>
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

typedef std::vector<std::string> Strs;
std::vector<std::string> grid;
Strs tokens;

char at(int x, int y) {
    if (y >= 0 && y < (int)grid.size() && x >= 0 && x < (int)grid[y].size()) return grid[y][x];
    return '.';
}

std::string join(const Strs& v) {
    std::string s;
    for (size_t i = 0; i < v.size(); i++) s += (i ? "," : "") + v[i];
    return s;
}

bool compress(size_t i, std::vector<Strs>& funcs, std::string& seq) {
    if (i == tokens.size()) return true;
    if (seq.size() >= 10) return false;
    for (size_t k = 0; k < funcs.size(); k++) {
        const Strs f = funcs[k];
        if (i + f.size() <= tokens.size() && std::equal(f.begin(), f.end(), tokens.begin() + i)) {
            seq.push_back("ABC"[k]);
            if (compress(i + f.size(), funcs, seq)) return true;
            seq.pop_back();
        }
    }
    if (funcs.size() < 3) {
        for (size_t n = 1; i + n <= tokens.size(); n++) {
            Strs f(tokens.begin() + i, tokens.begin() + i + n);
            if (join(f).size() > 20) break;
            funcs.push_back(f);
            seq.push_back("ABC"[funcs.size() - 1]);
            if (compress(i + n, funcs, seq)) return true;
            seq.pop_back();
            funcs.pop_back();
        }
    }
    return false;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string tok;
    std::vector<long long> prog;
    while (std::getline(f, tok, ',')) prog.push_back(std::stoll(tok));
    VM vm(prog);
    vm.run();
    std::string view;
    for (long long c : vm.out) view += (char)c;
    while (!view.empty() && view.back() == '\n') view.pop_back();
    std::istringstream is(view);
    std::string line;
    while (std::getline(is, line)) grid.push_back(line);

    int x = 0, y = 0, dx = 0, dy = 0;
    long long sum = 0;
    for (int j = 0; j < (int)grid.size(); j++)
        for (int i = 0; i < (int)grid[j].size(); i++) {
            if (at(i, j) == '#' && at(i + 1, j) == '#' && at(i - 1, j) == '#' && at(i, j + 1) == '#' && at(i, j - 1) == '#') sum += i * j;
            char c = grid[j][i];
            if (c == '^') { x = i; y = j; dx = 0; dy = -1; }
            if (c == 'v') { x = i; y = j; dx = 0; dy = 1; }
            if (c == '<') { x = i; y = j; dx = -1; dy = 0; }
            if (c == '>') { x = i; y = j; dx = 1; dy = 0; }
        }
    printf("%lld\n", sum);

    for (;;) {
        std::string turn;
        int ndx, ndy;
        if (at(x + dy, y - dx) == '#') { turn = "L"; ndx = dy; ndy = -dx; }
        else if (at(x - dy, y + dx) == '#') { turn = "R"; ndx = -dy; ndy = dx; }
        else break;
        dx = ndx; dy = ndy;
        int n = 0;
        while (at(x + dx, y + dy) == '#') { x += dx; y += dy; n++; }
        tokens.push_back(turn);
        tokens.push_back(std::to_string(n));
    }

    std::vector<Strs> funcs;
    std::string seq;
    if (!compress(0, funcs, seq)) throw std::runtime_error("no compression");
    Strs mainSeq;
    for (char c : seq) mainSeq.push_back(std::string(1, c));
    std::string input = join(mainSeq) + "\n";
    for (auto& fn : funcs) input += join(fn) + "\n";
    input += "n\n";
    VM vm2(prog);
    vm2.m[0] = 2;
    for (char c : input) vm2.inp.push_back(c);
    vm2.run();
    printf("%lld\n", vm2.out.back());
}
