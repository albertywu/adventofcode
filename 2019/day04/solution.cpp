// Brute-force the range: digits non-decreasing; part 1 needs a run >= 2, part 2 a run of exactly 2.
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    int lo, hi; char dash;
    in >> lo >> dash >> hi;
    int p1 = 0, p2 = 0;
    for (int n = lo; n <= hi; n++) {
        std::string s = std::to_string(n);
        bool ok = true, big = false, two = false;
        for (size_t i = 0; i < s.size();) {
            size_t j = i;
            while (j < s.size() && s[j] == s[i]) j++;
            if (i > 0 && s[i] < s[i - 1]) ok = false;
            if (j - i >= 2) big = true;
            if (j - i == 2) two = true;
            i = j;
        }
        if (!ok) continue;
        p1 += big; p2 += two;
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
