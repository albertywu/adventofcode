// Five Intcode amps chained; try every phase permutation (0-4 plain chain, 5-9 feedback loop) and keep the max.
#include <algorithm>
#include <deque>
#include <fstream>
#include <iostream>
#include <numeric>
#include <stdexcept>
#include <string>
#include <vector>

// Intcode computer: run() executes until halt or until it needs input that is not queued.
struct Intcode {
    std::vector<long long> mem;
    size_t ip = 0;
    long long rel = 0;
    std::deque<long long> inputs;
    std::vector<long long> outputs;
    bool halted = false;

    explicit Intcode(const std::vector<long long>& prog) : mem(prog) {}

    // Address of the n-th parameter (1-based) of the current instruction.
    size_t addr(int n) {
        long long div = 1;
        for (int i = 0; i < n + 1; i++) div *= 10;
        int mode = mem[ip] / div % 10;
        size_t p = ip + n;
        size_t a = mode == 0 ? mem[p] : mode == 1 ? p : mem[p] + rel;
        if (a >= mem.size()) mem.resize(a + 1, 0);
        return a;
    }

    void run() {
        for (;;) {
            int op = mem[ip] % 100;
            if (op == 99) { halted = true; return; }
            if (op == 1 || op == 2 || op == 7 || op == 8) {
                size_t a = addr(1), b = addr(2), c = addr(3);
                long long x = mem[a], y = mem[b];
                mem[c] = op == 1 ? x + y : op == 2 ? x * y : op == 7 ? x < y : x == y;
                ip += 4;
            } else if (op == 3) {
                if (inputs.empty()) return;
                mem[addr(1)] = inputs.front();
                inputs.pop_front();
                ip += 2;
            } else if (op == 4) {
                outputs.push_back(mem[addr(1)]);
                ip += 2;
            } else if (op == 5 || op == 6) {
                size_t a = addr(1), b = addr(2);
                if ((mem[a] != 0) == (op == 5)) ip = mem[b]; else ip += 3;
            } else if (op == 9) {
                rel += mem[addr(1)];
                ip += 2;
            } else {
                throw std::runtime_error("bad opcode " + std::to_string(op));
            }
        }
    }
};

// Run the amps in a ring until the last one halts; return its final output.
long long thrust(const std::vector<long long>& prog, const std::vector<int>& phases) {
    std::vector<Intcode> amps(phases.size(), Intcode(prog));
    for (size_t i = 0; i < amps.size(); i++) amps[i].inputs.push_back(phases[i]);
    long long signal = 0;
    while (!amps.back().halted) {
        for (auto& a : amps) {
            a.inputs.push_back(signal);
            a.run();
            signal = a.outputs.back();
            a.outputs.pop_back();
        }
    }
    return signal;
}

long long best(const std::vector<long long>& prog, int lo) {
    std::vector<int> phases(5);
    std::iota(phases.begin(), phases.end(), lo);
    long long result = 0;
    do result = std::max(result, thrust(prog, phases));
    while (std::next_permutation(phases.begin(), phases.end()));
    return result;
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<long long> prog;
    long long v; char ch;
    while (in >> v) { prog.push_back(v); in >> ch; }
    std::cout << best(prog, 0) << "\n" << best(prog, 5) << "\n";
}
