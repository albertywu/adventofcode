// Sum digits equal to the digit `step` ahead (circular): step 1 for part 1, len/2 for part 2.
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string s;
    f >> s;
    size_t n = s.size();
    auto solve = [&](size_t step) {
        int t = 0;
        for (size_t i = 0; i < n; i++)
            if (s[i] == s[(i + step) % n]) t += s[i] - '0';
        return t;
    };
    std::cout << solve(1) << "\n" << solve(n / 2) << "\n";
}
