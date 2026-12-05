// Part 1: the root is the program nobody holds up. Part 2: walk down into the odd-weight subtree
// until its children are balanced; that node's weight must change by the difference of totals.
#include <fstream>
#include <iostream>
#include <map>
#include <regex>
#include <set>
#include <string>
#include <vector>

std::map<std::string, long> weight, total;
std::map<std::string, std::vector<std::string>> kids;

long tot(const std::string& n) {
    long t = weight[n];
    for (auto& c : kids[n]) t += tot(c);
    return total[n] = t;
}

// If n's children are unbalanced: set good (common total) and odd (the odd child), return true.
bool imbalance(const std::string& n, long& good, std::string& odd) {
    std::map<long, int> counts;
    for (auto& c : kids[n]) counts[total[c]]++;
    if (counts.size() < 2) return false;
    for (auto& [t, k] : counts) if (k > 1) good = t;
    for (auto& c : kids[n]) if (total[c] != good) { odd = c; break; }
    return true;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    std::vector<std::string> order;
    std::regex name_re("[a-z]+");
    while (std::getline(f, line)) {
        std::vector<std::string> names;
        for (std::sregex_iterator it(line.begin(), line.end(), name_re), end; it != end; ++it) names.push_back(it->str());
        if (names.empty()) continue;
        weight[names[0]] = std::stol(line.substr(line.find('(') + 1));
        kids[names[0]] = std::vector<std::string>(names.begin() + 1, names.end());
        order.push_back(names[0]);
    }
    std::set<std::string> held;
    for (auto& [n, cs] : kids) for (auto& c : cs) held.insert(c);
    std::string root;
    for (auto& n : order) if (!held.count(n)) root = n;
    tot(root);
    long want = 0;
    std::string node;
    imbalance(root, want, node);
    long w;
    std::string nx;
    while (imbalance(node, w, nx)) { want = w; node = nx; }
    std::cout << root << "\n" << weight[node] + want - total[node] << "\n";
}
