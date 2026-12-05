// Simulate the jump maze. Part 1: offset always +1 after a jump; part 2: -1 if offset >= 3 else +1.
#include <fstream>
#include <iostream>
#include <vector>

static long run(const std::vector<long>& base, bool strange) {
    std::vector<long> j = base;
    long pc = 0, steps = 0;
    while (pc >= 0 && pc < (long)j.size()) {
        long o = j[pc];
        j[pc] += (strange && o >= 3) ? -1 : 1;
        pc += o;
        steps++;
    }
    return steps;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::vector<long> base;
    for (long v; f >> v;) base.push_back(v);
    std::cout << run(base, false) << "\n" << run(base, true) << "\n";
}
