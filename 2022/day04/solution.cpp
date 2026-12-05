// Pairs "a-b,c-d": p1 counts fully-contained ranges, p2 counts any overlap.
#include <cstdio>
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    int p1 = 0, p2 = 0;
    while (std::getline(in, line)) {
        int a, b, c, d;
        if (sscanf(line.c_str(), "%d-%d,%d-%d", &a, &b, &c, &d) != 4) continue;
        if ((a <= c && d <= b) || (c <= a && b <= d)) p1++;
        if (a <= d && c <= b) p2++;
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
