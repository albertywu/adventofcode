// Priority of the item common to both rucksack halves (p1) / to each group of three rucksacks (p2).
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

int prio(char c) { return c >= 'a' ? c - 96 : c - 38; }

int common(const std::vector<std::string>& strs) {
    for (char c : strs[0]) {
        bool ok = true;
        for (size_t i = 1; i < strs.size(); i++)
            if (strs[i].find(c) == std::string::npos) ok = false;
        if (ok) return prio(c);
    }
    return 0;
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::string> lines;
    std::string line;
    while (std::getline(in, line))
        if (!line.empty()) lines.push_back(line);
    long p1 = 0, p2 = 0;
    for (auto& l : lines) {
        size_t h = l.size() / 2;
        p1 += common({l.substr(0, h), l.substr(h)});
    }
    for (size_t i = 0; i + 2 < lines.size(); i += 3)
        p2 += common({lines[i], lines[i + 1], lines[i + 2]});
    std::cout << p1 << "\n" << p2 << "\n";
}
