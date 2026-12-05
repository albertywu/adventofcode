// Day 23: 50 Intcode NICs stepped round-robin (-1 when a NIC has no input). Packets to 255 go to the NAT;
// when a whole round has no traffic the network is idle and the NAT resends its last packet to address 0.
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

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string tok;
    std::vector<long long> prog;
    while (std::getline(f, tok, ',')) prog.push_back(std::stoll(tok));
    std::vector<VM> nics(50, VM(prog));
    for (int i = 0; i < 50; i++) nics[i].inp.push_back(i);
    bool haveNat = false, haveFirst = false, haveLast = false;
    long long natX = 0, natY = 0, lastSent = 0;
    for (;;) {
        bool active = false;
        for (auto& n : nics) {
            bool hadInput = !n.inp.empty();
            if (!hadInput) n.inp.push_back(-1);
            n.run();
            if (hadInput || !n.out.empty()) active = true;
            for (size_t j = 0; j + 2 < n.out.size(); j += 3) {
                long long dest = n.out[j], x = n.out[j + 1], y = n.out[j + 2];
                if (dest == 255) {
                    natX = x; natY = y; haveNat = true;
                    if (!haveFirst) { haveFirst = true; printf("%lld\n", y); }
                } else {
                    nics[dest].inp.push_back(x);
                    nics[dest].inp.push_back(y);
                }
            }
            n.out.clear();
        }
        if (!active && haveNat) {
            if (haveLast && natY == lastSent) { printf("%lld\n", natY); return 0; }
            lastSent = natY; haveLast = true;
            nics[0].inp.push_back(natX);
            nics[0].inp.push_back(natY);
        }
    }
}
