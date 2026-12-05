// Run the CPU: x is tracked per cycle. p1 sums cycle*x at cycles 20,60,..; p2 draws a CRT and OCRs the 4x6 letters.
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>

const std::map<std::string, char> FONT = {
    {".##.#..##..######..##..#", 'A'},
    {"###.#..####.#..##..####.", 'B'},
    {".##.#..##...#...#..#.##.", 'C'},
    {"#####...###.#...#...####", 'E'},
    {"#####...###.#...#...#...", 'F'},
    {".##.#..##...#.###..#.###", 'G'},
    {"#..##..######..##..##..#", 'H'},
    {".###..#...#...#...#..###", 'I'},
    {"..##...#...#...##..#.##.", 'J'},
    {"#..##.#.##..#.#.#.#.#..#", 'K'},
    {"#...#...#...#...#...####", 'L'},
    {".##.#..##..##..##..#.##.", 'O'},
    {"###.#..##..####.#...#...", 'P'},
    {"###.#..##..####.#.#.#..#", 'R'},
    {".####...#....##....####.", 'S'},
    {"#..##..##..##..##..#.##.", 'U'},
    {"#..##..#.##...#...#...#.", 'Y'},
    {"####...#..#..#..#...####", 'Z'},
};

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<long> xs;  // x during each cycle
    long x = 1;
    std::string line;
    while (std::getline(in, line)) {
        if (line == "noop") xs.push_back(x);
        else if (!line.empty()) {
            xs.push_back(x);
            xs.push_back(x);
            x += std::stol(line.substr(5));
        }
    }
    long p1 = 0;
    for (size_t i = 19; i < xs.size(); i += 40) p1 += (long)(i + 1) * xs[i];
    std::cout << p1 << "\n";
    std::string screen[6];
    for (int r = 0; r < 6; r++)
        for (int c = 0; c < 40; c++) screen[r] += std::labs(c - xs[r * 40 + c]) <= 1 ? '#' : '.';
    std::string word;
    for (int c = 0; c < 40; c += 5) {
        std::string key;
        for (auto& row : screen) key += row.substr(c, 4);
        auto it = FONT.find(key);
        word += it == FONT.end() ? '?' : it->second;
    }
    std::cout << word << "\n";
}
