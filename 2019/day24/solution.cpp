// Day 24: part 1 iterates the flat 5x5 automaton until a layout repeats (biodiversity = bit mask).
// Part 2 is the same rules on recursively nested grids, tracked as a sparse set of (x, y, level) bugs.
#include <cstdio>
#include <fstream>
#include <map>
#include <set>
#include <string>
#include <tuple>
#include <vector>

const int MINUTES = 200;
typedef std::tuple<int, int, int> Cell;
const int DX[4] = {1, -1, 0, 0}, DY[4] = {0, 0, 1, -1};

std::set<Cell> step(const std::set<Cell>& bugs, std::vector<Cell> (*neighbors)(Cell)) {
    std::map<Cell, int> counts;
    for (auto& b : bugs)
        for (auto& n : neighbors(b)) counts[n]++;
    std::set<Cell> next;
    for (auto& [c, k] : counts)
        if (k == 1 || (k == 2 && !bugs.count(c))) next.insert(c);
    return next;
}

std::vector<Cell> flat_neighbors(Cell c) {
    auto [x, y, l] = c;
    std::vector<Cell> out;
    for (int k = 0; k < 4; k++) {
        int nx = x + DX[k], ny = y + DY[k];
        if (nx >= 0 && nx < 5 && ny >= 0 && ny < 5) out.push_back({nx, ny, 0});
    }
    return out;
}

std::vector<Cell> rec_neighbors(Cell c) {
    auto [x, y, l] = c;
    std::vector<Cell> out;
    for (int k = 0; k < 4; k++) {
        int dx = DX[k], dy = DY[k], nx = x + dx, ny = y + dy;
        if (nx < 0 || nx > 4 || ny < 0 || ny > 4) out.push_back({2 + dx, 2 + dy, l - 1});
        else if (nx == 2 && ny == 2)
            for (int i = 0; i < 5; i++) {
                if (dx > 0) out.push_back({0, i, l + 1});
                else if (dx < 0) out.push_back({4, i, l + 1});
                else if (dy > 0) out.push_back({i, 0, l + 1});
                else out.push_back({i, 4, l + 1});
            }
        else out.push_back({nx, ny, l});
    }
    return out;
}

unsigned rating(const std::set<Cell>& bugs) {
    unsigned k = 0;
    for (auto& [x, y, l] : bugs) k |= 1u << (y * 5 + x);
    return k;
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::vector<std::string> rows;
    std::string line;
    while (std::getline(f, line)) if (!line.empty()) rows.push_back(line);
    std::set<Cell> start;
    for (int y = 0; y < 5; y++)
        for (int x = 0; x < 5; x++)
            if (rows[y][x] == '#') start.insert({x, y, 0});
    std::set<Cell> bugs = start;
    std::set<unsigned> seen;
    while (seen.insert(rating(bugs)).second) bugs = step(bugs, flat_neighbors);
    printf("%u\n", rating(bugs));

    bugs.clear();
    for (auto& c : start)
        if (std::get<0>(c) != 2 || std::get<1>(c) != 2) bugs.insert(c);
    for (int i = 0; i < MINUTES; i++) bugs = step(bugs, rec_neighbors);
    printf("%zu\n", bugs.size());
}
