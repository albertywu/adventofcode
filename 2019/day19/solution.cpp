// Day 19: probe the tractor beam with a fresh VM per point. Part 2 walks down the beam's left edge and checks
// whether the square's top-right corner (x+99, y-99) is also inside the beam.
#include <cstdio>
#include <deque>
#include <fstream>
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

std::vector<long long> prog;

bool pulled(long long x, long long y) {
    VM vm(prog);
    vm.inp.push_back(x);
    vm.inp.push_back(y);
    vm.run();
    return vm.out[0] == 1;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string tok;
    while (std::getline(f, tok, ',')) prog.push_back(std::stoll(tok));
    int count = 0;
    for (int y = 0; y < 50; y++)
        for (int x = 0; x < 50; x++) count += pulled(x, y);
    printf("%d\n", count);

    long long x = 0, y = 100;
    for (;;) {
        while (!pulled(x, y)) x++;
        if (pulled(x + 99, y - 99)) { printf("%lld\n", x * 10000 + y - 99); return 0; }
        y++;
    }
}
