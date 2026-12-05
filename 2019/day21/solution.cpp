// Day 21: springdroid. Jump when any of A,B,C is a hole and D is ground; in RUN mode also require that after
// landing we can step (E) or jump (H) again. Just feed these springscript programs to the Intcode VM.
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

long long hull_damage(const std::vector<std::string>& script) {
    VM vm(prog);
    for (auto& line : script)
        for (char c : line + "\n") vm.inp.push_back(c);
    vm.run();
    long long last = vm.out.back();
    if (last < 128) {
        std::string view;
        for (long long c : vm.out) view += (char)c;
        throw std::runtime_error("droid fell:\n" + view);
    }
    return last;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string tok;
    while (std::getline(f, tok, ',')) prog.push_back(std::stoll(tok));
    std::vector<std::string> jump = {"NOT A J", "NOT B T", "OR T J", "NOT C T", "OR T J", "AND D J"};
    auto walk = jump, run = jump;
    walk.push_back("WALK");
    for (auto s : {"NOT E T", "NOT T T", "OR H T", "AND T J", "RUN"}) run.push_back(s);
    printf("%lld\n%lld\n", hull_damage(walk), hull_damage(run));
}
