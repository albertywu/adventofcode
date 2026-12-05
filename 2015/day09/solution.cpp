// Day 9: shortest and longest Hamiltonian path over all permutations of the (few) locations.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <vector>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::map<std::string, int> idx;
    auto id = [&](const std::string& s) {
        auto it = idx.find(s);
        if (it != idx.end()) return it->second;
        int n = idx.size();
        idx[s] = n;
        return n;
    };
    struct Edge { int a, b, d; };
    std::vector<Edge> edges;
    std::string line;
    while (std::getline(f, line)) {
        std::istringstream ss(line);
        std::string a, to, b, eq;
        int d;
        if (!(ss >> a >> to >> b >> eq >> d)) continue;
        int ia = id(a), ib = id(b);
        edges.push_back({ia, ib, d});
    }
    int n = idx.size();
    std::vector<std::vector<int>> dist(n, std::vector<int>(n, 0));
    for (auto& e : edges) dist[e.a][e.b] = dist[e.b][e.a] = e.d;
    std::vector<int> perm(n);
    for (int i = 0; i < n; i++) perm[i] = i;
    long best = 1L << 60, worst = 0;
    do {
        long total = 0;
        for (int i = 0; i + 1 < n; i++) total += dist[perm[i]][perm[i + 1]];
        best = std::min(best, total);
        worst = std::max(worst, total);
    } while (std::next_permutation(perm.begin(), perm.end()));
    std::cout << best << "\n" << worst << "\n";
}
