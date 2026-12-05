// Day 7: memoized recursive evaluation of the wire graph; part 2 overrides wire b with part 1's a.
#include <cctype>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <vector>

std::map<std::string, std::vector<std::string>> rules;

uint16_t val(const std::string& x, std::map<std::string, uint16_t>& cache) {
    if (isdigit((unsigned char)x[0])) return (uint16_t)std::stoi(x);
    auto it = cache.find(x);
    if (it != cache.end()) return it->second;
    const auto& t = rules[x];
    uint16_t r;
    if (t.size() == 1) r = val(t[0], cache);
    else if (t.size() == 2) r = (uint16_t)~val(t[1], cache);
    else {
        uint16_t a = val(t[0], cache), b = val(t[2], cache);
        if (t[1] == "AND") r = a & b;
        else if (t[1] == "OR") r = a | b;
        else if (t[1] == "LSHIFT") r = (uint16_t)(a << b);
        else r = a >> b;
    }
    cache[x] = r;
    return r;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    while (std::getline(f, line)) {
        auto arrow = line.find(" -> ");
        if (arrow == std::string::npos) continue;
        std::istringstream ss(line.substr(0, arrow));
        std::vector<std::string> toks;
        for (std::string w; ss >> w;) toks.push_back(w);
        std::string out = line.substr(arrow + 4);
        while (!out.empty() && isspace((unsigned char)out.back())) out.pop_back();
        rules[out] = toks;
    }
    std::map<std::string, uint16_t> c1;
    uint16_t a = val("a", c1);
    std::map<std::string, uint16_t> c2{{"b", a}};
    std::cout << a << "\n" << val("a", c2) << "\n";
}
