// Sum calories per elf (blank-line separated groups); part 1 max, part 2 top-3 sum.
#include <algorithm>
#include <fstream>
#include <functional>
#include <iostream>
#include <string>
#include <vector>

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<long> totals;
    std::string line;
    long cur = 0;
    bool any = false;
    while (std::getline(in, line)) {
        if (line.empty()) {
            if (any) totals.push_back(cur);
            cur = 0;
            any = false;
        } else {
            cur += std::stol(line);
            any = true;
        }
    }
    if (any) totals.push_back(cur);
    std::sort(totals.begin(), totals.end(), std::greater<long>());
    std::cout << totals[0] << "\n" << totals[0] + totals[1] + totals[2] << "\n";
}
