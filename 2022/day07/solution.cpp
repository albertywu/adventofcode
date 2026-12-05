// Walk the terminal log with a stack of running directory sizes; pop on "cd .." to finalize a directory total.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

std::vector<long> sizes, stk;

void pop() {
    long s = stk.back();
    stk.pop_back();
    sizes.push_back(s);
    if (!stk.empty()) stk.back() += s;
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    while (std::getline(in, line)) {
        if (line == "$ cd /") stk = {0};
        else if (line == "$ cd ..") pop();
        else if (line.rfind("$ cd ", 0) == 0) stk.push_back(0);
        else if (!line.empty() && isdigit((unsigned char)line[0])) stk.back() += std::stol(line);
    }
    while (!stk.empty()) pop();
    long p1 = 0, need = 30000000 - (70000000 - sizes.back()), best = sizes.back();
    for (long s : sizes) {
        if (s <= 100000) p1 += s;
        if (s >= need) best = std::min(best, s);
    }
    std::cout << p1 << "\n" << best << "\n";
}
