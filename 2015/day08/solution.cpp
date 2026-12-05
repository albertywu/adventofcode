// Day 8: part 1 = code length minus decoded length; part 2 = re-encoded length minus code length.
#include <fstream>
#include <iostream>
#include <string>

size_t decoded_len(const std::string& s) {
    std::string body = s.substr(1, s.size() - 2);
    size_t i = 0, n = 0;
    while (i < body.size()) {
        i += body[i] == '\\' ? (body[i + 1] == 'x' ? 4 : 2) : 1;
        n++;
    }
    return n;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string s;
    long p1 = 0, p2 = 0;
    while (f >> s) {
        p1 += s.size() - decoded_len(s);
        p2 += 2;
        for (char c : s) p2 += (c == '"' || c == '\\');
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
