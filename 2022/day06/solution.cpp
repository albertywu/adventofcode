// First position where the last N characters are all distinct (N=4 then 14); answer is the 1-based end index.
#include <fstream>
#include <iostream>
#include <set>
#include <string>

int find(const std::string& s, size_t n) {
    for (size_t i = n; i <= s.size(); i++) {
        std::set<char> seen(s.begin() + (i - n), s.begin() + i);
        if (seen.size() == n) return (int)i;
    }
    return -1;
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::string s;
    std::getline(in, s);
    while (!s.empty() && isspace((unsigned char)s.back())) s.pop_back();
    std::cout << find(s, 4) << "\n" << find(s, 14) << "\n";
}
