// Day 1: track floor with +1/-1 per paren; part 2 = first index where floor hits -1.
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string s;
    std::getline(f, s);
    long floor = 0, first = 0;
    for (size_t i = 0; i < s.size(); i++) {
        if (s[i] != '(' && s[i] != ')') continue;
        floor += s[i] == '(' ? 1 : -1;
        if (floor == -1 && !first) first = i + 1;
    }
    std::cout << floor << "\n" << first << "\n";
}
