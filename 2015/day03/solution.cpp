// Day 3: walk and record visited coordinates; part 2 alternates moves between Santa and Robo-Santa.
#include <fstream>
#include <iostream>
#include <set>
#include <string>
#include <utility>
#include <vector>

using Pt = std::pair<int, int>;

size_t houses(const std::string& s, size_t n) {
    std::vector<Pt> pos(n, Pt{0, 0});
    std::set<Pt> seen{{0, 0}};
    for (size_t i = 0; i < s.size(); i++) {
        Pt& p = pos[i % n];
        switch (s[i]) {
            case '^': p.second++; break;
            case 'v': p.second--; break;
            case '>': p.first++; break;
            case '<': p.first--; break;
        }
        seen.insert(p);
    }
    return seen.size();
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string s;
    std::getline(f, s);
    std::cout << houses(s, 1) << "\n" << houses(s, 2) << "\n";
}
