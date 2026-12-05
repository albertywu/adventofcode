// Day 1: product of the three most / least common IDs.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <vector>

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::map<long long, int> counts;
    long long id;
    while (in >> id) counts[id]++;
    std::vector<std::pair<long long, int>> byFreq(counts.begin(), counts.end());
    std::stable_sort(byFreq.begin(), byFreq.end(), [](auto& a, auto& b) { return a.second < b.second; });
    size_t n = byFreq.size();
    std::cout << byFreq[n - 1].first * byFreq[n - 2].first * byFreq[n - 3].first << "\n";
    std::cout << byFreq[0].first * byFreq[1].first * byFreq[2].first << "\n";
}
