// Day 10: iterate look-and-say 40 and 50 times with a run-length scan.
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string s;
    std::getline(f, s);
    size_t p1 = 0, p2 = 0;
    for (int step = 1; step <= 50; step++) {
        std::string out;
        for (size_t i = 0; i < s.size();) {
            size_t j = i;
            while (j < s.size() && s[j] == s[i]) j++;
            out += std::to_string(j - i);
            out += s[i];
            i = j;
        }
        s = out;
        if (step == 40) p1 = s.size();
        if (step == 50) p2 = s.size();
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
