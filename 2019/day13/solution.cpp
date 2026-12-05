// Day 13: Intcode arcade. Part 1 counts block tiles drawn; part 2 plays with the paddle chasing the ball.
#include <cstdio>
#include <deque>
#include <fstream>
#include <map>
#include <sstream>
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

std::pair<std::map<std::pair<long long, long long>, long long>, long long> play(const std::vector<long long>& prog, bool quarters) {
    VM vm(prog);
    if (quarters) vm.m[0] = 2;
    std::map<std::pair<long long, long long>, long long> screen;
    long long score = 0, ball = 0, paddle = 0;
    for (;;) {
        vm.run();
        for (size_t i = 0; i + 2 < vm.out.size(); i += 3) {
            long long x = vm.out[i], y = vm.out[i + 1], t = vm.out[i + 2];
            if (x == -1 && y == 0) score = t;
            else {
                screen[{x, y}] = t;
                if (t == 3) paddle = x; else if (t == 4) ball = x;
            }
        }
        vm.out.clear();
        if (vm.halted) return {screen, score};
        vm.inp.push_back((ball > paddle) - (ball < paddle));
    }
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string tok;
    std::vector<long long> prog;
    while (std::getline(f, tok, ',')) prog.push_back(std::stoll(tok));
    int blocks = 0;
    for (auto& [pos, t] : play(prog, false).first) blocks += t == 2;
    printf("%d\n%lld\n", blocks, play(prog, true).second);
}
