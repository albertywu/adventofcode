// Single-pass state machine. Part 1: sum of group depths; part 2: non-cancelled characters inside garbage.
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string s;
    f >> s;
    long depth = 0, score = 0, garbage = 0;
    bool in_garbage = false, skip = false;
    for (char ch : s) {
        if (skip) skip = false;
        else if (ch == '!') skip = true;
        else if (in_garbage) {
            if (ch == '>') in_garbage = false;
            else garbage++;
        } else if (ch == '<') in_garbage = true;
        else if (ch == '{') score += ++depth;
        else if (ch == '}') depth--;
    }
    std::cout << score << "\n" << garbage << "\n";
}
