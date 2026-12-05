// Day 6: 1000x1000 grid; part 1 on/off/toggle booleans, part 2 brightness (+1, -1 floored at 0, +2).
#include <algorithm>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::vector<char> on(1000000, 0);
    std::vector<long> bright(1000000, 0);
    std::string line;
    while (std::getline(f, line)) {
        std::string cmd;
        size_t pos;
        if (line.rfind("turn on ", 0) == 0) { cmd = "on"; pos = 8; }
        else if (line.rfind("turn off ", 0) == 0) { cmd = "off"; pos = 9; }
        else if (line.rfind("toggle ", 0) == 0) { cmd = "toggle"; pos = 7; }
        else continue;
        int x1, y1, x2, y2;
        sscanf(line.c_str() + pos, "%d,%d through %d,%d", &x1, &y1, &x2, &y2);
        for (int x = x1; x <= x2; x++)
            for (int y = y1; y <= y2; y++) {
                int i = x * 1000 + y;
                if (cmd == "on") { on[i] = 1; bright[i]++; }
                else if (cmd == "off") { on[i] = 0; bright[i] = std::max(0L, bright[i] - 1); }
                else { on[i] ^= 1; bright[i] += 2; }
            }
    }
    long lit = 0, total = 0;
    for (int i = 0; i < 1000000; i++) { lit += on[i]; total += bright[i]; }
    std::cout << lit << "\n" << total << "\n";
}
