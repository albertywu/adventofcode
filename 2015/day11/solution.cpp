// Day 11: increment the password like a base-26 counter until it meets the three rules; part 2 = next after that.
#include <fstream>
#include <iostream>
#include <set>
#include <string>

void increment(std::string& p) {
    for (int i = (int)p.size() - 1; i >= 0; i--) {
        if (p[i] == 'z') p[i] = 'a';
        else { p[i]++; return; }
    }
}

bool valid(const std::string& p) {
    if (p.find_first_of("iol") != std::string::npos) return false;
    bool straight = false;
    for (size_t i = 0; i + 2 < p.size(); i++)
        if (p[i] + 1 == p[i + 1] && p[i] + 2 == p[i + 2]) straight = true;
    if (!straight) return false;
    std::set<char> pairs;
    for (size_t i = 0; i + 1 < p.size(); i++)
        if (p[i] == p[i + 1]) pairs.insert(p[i]);
    return pairs.size() >= 2;
}

std::string next_password(std::string p) {
    do increment(p);
    while (!valid(p));
    return p;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string p;
    std::getline(f, p);
    std::string p1 = next_password(p);
    std::cout << p1 << "\n" << next_password(p1) << "\n";
}
