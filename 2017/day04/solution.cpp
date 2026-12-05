// Part 1: lines with no repeated word. Part 2: no two words that are anagrams (compare sorted letters).
#include <algorithm>
#include <fstream>
#include <iostream>
#include <set>
#include <sstream>
#include <string>
#include <vector>

static bool ok(const std::vector<std::string>& w) {
    return std::set<std::string>(w.begin(), w.end()).size() == w.size();
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    int p1 = 0, p2 = 0;
    while (std::getline(f, line)) {
        std::istringstream ss(line);
        std::vector<std::string> w;
        for (std::string x; ss >> x;) w.push_back(x);
        if (w.empty()) continue;
        if (ok(w)) p1++;
        for (auto& x : w) std::sort(x.begin(), x.end());
        if (ok(w)) p2++;
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
