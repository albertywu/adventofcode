// Interpret the register instructions. Part 1: max register at the end; part 2: max value ever held.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    std::map<std::string, long> reg;
    long peak = 0;
    while (std::getline(f, line)) {
        std::istringstream ss(line);
        std::string r, op, iff, c, cmp;
        long amt, val;
        if (!(ss >> r >> op >> amt >> iff >> c >> cmp >> val)) continue;
        reg.emplace(r, 0);
        long cv = reg.emplace(c, 0).first->second;
        bool ok = cmp == ">" ? cv > val : cmp == "<" ? cv < val : cmp == ">=" ? cv >= val
                : cmp == "<=" ? cv <= val : cmp == "==" ? cv == val : cv != val;
        if (ok) {
            reg[r] += op == "dec" ? -amt : amt;
            peak = std::max(peak, reg[r]);
        }
    }
    long best = reg.begin()->second;
    for (auto& [k, v] : reg) best = std::max(best, v);
    std::cout << best << "\n" << peak << "\n";
}
