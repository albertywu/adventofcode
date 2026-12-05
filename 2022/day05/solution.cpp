// Parse stacks from the drawing (crate letters at column 1+4i), then apply moves one-by-one (p1) or in bulk (p2).
#include <algorithm>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

using Stacks = std::vector<std::string>;

std::string run(Stacks st, const std::vector<std::string>& moves, bool bulk) {
    for (auto& m : moves) {
        int k, a, b;
        sscanf(m.c_str(), "move %d from %d to %d", &k, &a, &b);
        a--;
        b--;
        std::string chunk = st[a].substr(st[a].size() - k);
        st[a].resize(st[a].size() - k);
        if (!bulk) std::reverse(chunk.begin(), chunk.end());
        st[b] += chunk;
    }
    std::string out;
    for (auto& s : st)
        if (!s.empty()) out += s.back();
    return out;
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::string> rows, moves;
    std::string line;
    while (std::getline(in, line) && !line.empty()) rows.push_back(line);
    while (std::getline(in, line))
        if (!line.empty()) moves.push_back(line);
    rows.pop_back();
    size_t n = (rows.back().size() + 1) / 4;
    Stacks st(n);
    for (int r = (int)rows.size() - 1; r >= 0; r--)
        for (size_t i = 0; i < n; i++)
            if (1 + 4 * i < rows[r].size() && rows[r][1 + 4 * i] != ' ') st[i] += rows[r][1 + 4 * i];
    std::cout << run(st, moves, false) << "\n" << run(st, moves, true) << "\n";
}
