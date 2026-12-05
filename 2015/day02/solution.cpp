// Day 2: per box (l,w,h): paper = surface + smallest face; ribbon = smallest face perimeter + volume.
#include <algorithm>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    long paper = 0, ribbon = 0;
    while (std::getline(f, line)) {
        long d[3];
        if (sscanf(line.c_str(), "%ldx%ldx%ld", &d[0], &d[1], &d[2]) != 3) continue;
        std::sort(d, d + 3);
        paper += 2 * (d[0] * d[1] + d[1] * d[2] + d[0] * d[2]) + d[0] * d[1];
        ribbon += 2 * (d[0] + d[1]) + d[0] * d[1] * d[2];
    }
    std::cout << paper << "\n" << ribbon << "\n";
}
