// Parent map; part 1 sums depths, part 2 is the tree distance between YOU's and SAN's parents.
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>

std::map<std::string, std::string> parent;

std::vector<std::string> ancestors(std::string x) {
    std::vector<std::string> out;
    for (auto it = parent.find(x); it != parent.end(); it = parent.find(x)) {
        x = it->second;
        out.push_back(x);
    }
    return out;
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    while (in >> line) {
        size_t p = line.find(')');
        parent[line.substr(p + 1)] = line.substr(0, p);
    }
    size_t total = 0;
    for (auto& [k, v] : parent) total += ancestors(k).size();
    std::cout << total << "\n";
    std::map<std::string, int> you;
    auto ya = ancestors("YOU");
    for (size_t i = 0; i < ya.size(); i++) you[ya[i]] = i;
    auto sa = ancestors("SAN");
    for (size_t j = 0; j < sa.size(); j++)
        if (you.count(sa[j])) { std::cout << you[sa[j]] + j << "\n"; break; }
}
