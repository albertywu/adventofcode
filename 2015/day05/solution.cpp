// Day 5: count strings passing two rule sets, checked with plain scans over adjacent characters.
#include <fstream>
#include <iostream>
#include <string>

bool nice1(const std::string& s) {
    int vowels = 0;
    bool dbl = false;
    for (size_t i = 0; i < s.size(); i++) {
        if (std::string("aeiou").find(s[i]) != std::string::npos) vowels++;
        if (i + 1 < s.size() && s[i] == s[i + 1]) dbl = true;
    }
    for (const char* p : {"ab", "cd", "pq", "xy"})
        if (s.find(p) != std::string::npos) return false;
    return vowels >= 3 && dbl;
}

bool nice2(const std::string& s) {
    bool pair = false, sandwich = false;
    for (size_t i = 0; i + 1 < s.size(); i++)
        if (s.find(s.substr(i, 2), i + 2) != std::string::npos) pair = true;
    for (size_t i = 0; i + 2 < s.size(); i++)
        if (s[i] == s[i + 2]) sandwich = true;
    return pair && sandwich;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string s;
    int c1 = 0, c2 = 0;
    while (f >> s) {
        c1 += nice1(s);
        c2 += nice2(s);
    }
    std::cout << c1 << "\n" << c2 << "\n";
}
