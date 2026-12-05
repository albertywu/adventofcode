// Part 1: sum of (max-min) per row. Part 2: sum of a/b for the unique pair in each row where b divides a.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    long p1 = 0, p2 = 0;
    while (std::getline(f, line)) {
        std::istringstream ss(line);
        std::vector<long> r;
        for (long v; ss >> v;) r.push_back(v);
        if (r.empty()) continue;
        p1 += *std::max_element(r.begin(), r.end()) - *std::min_element(r.begin(), r.end());
        for (long a : r)
            for (long b : r)
                if (a != b && a % b == 0) p2 += a / b;
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
