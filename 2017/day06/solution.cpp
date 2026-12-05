// Redistribute the fullest bank (first on ties) until a configuration repeats.
// Part 1: steps until the first repeat; part 2: length of the cycle.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <vector>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::vector<int> b;
    for (int v; f >> v;) b.push_back(v);
    std::map<std::vector<int>, int> seen;
    int step = 0;
    while (!seen.count(b)) {
        seen[b] = step;
        size_t i = std::max_element(b.begin(), b.end()) - b.begin();  // first maximum
        int n = b[i];
        b[i] = 0;
        for (int k = 1; k <= n; k++) b[(i + k) % b.size()]++;
        step++;
    }
    std::cout << step << "\n" << step - seen[b] << "\n";
}
