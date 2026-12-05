// Split into 25x6 layers; part 1 checks the layer with fewest zeros, part 2 stacks layers (first non-2 pixel) and OCRs.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>

const int W = 25, H = 6;

const std::map<std::string, char> FONT = {
    {".##.#..##..######..##..#", 'A'}, {"###.#..####.#..##..####.", 'B'},
    {".##.#..##...#...#..#.##.", 'C'}, {"#####...###.#...#...####", 'E'},
    {"#####...###.#...#...#...", 'F'}, {".##.#..##...#.###..#.###", 'G'},
    {"#..##..######..##..##..#", 'H'}, {".###..#...#...#...#..###", 'I'},
    {"..##...#...#...##..#.##.", 'J'}, {"#..##.#.##..#.#.#.#.#..#", 'K'},
    {"#...#...#...#...#...####", 'L'}, {".##.#..##..##..##..#.##.", 'O'},
    {"###.#..##..####.#...#...", 'P'}, {"###.#..##..####.#.#.#..#", 'R'},
    {".####...#....##....####.", 'S'}, {"#..##..##..##..##..#.##.", 'U'},
    {"#..##..#.#.#..#...#...#.", 'Y'}, {"####...#..#..#..#...####", 'Z'},
};

// Read 4x6 glyphs spaced 5 columns apart; '?' for unknown shapes.
std::string ocr(const std::vector<std::string>& rows) {
    std::string out;
    for (size_t x = 0; x + 4 <= rows[0].size(); x += 5) {
        std::string key;
        for (auto& r : rows) key += r.substr(x, 4);
        auto it = FONT.find(key);
        out += it == FONT.end() ? '?' : it->second;
    }
    return out;
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::string data;
    in >> data;
    const int n = W * H;
    std::vector<std::string> layers;
    for (size_t i = 0; i + n <= data.size(); i += n) layers.push_back(data.substr(i, n));
    auto zeros = [](const std::string& l) { return std::count(l.begin(), l.end(), '0'); };
    auto best = *std::min_element(layers.begin(), layers.end(),
                                  [&](auto& a, auto& b) { return zeros(a) < zeros(b); });
    std::cout << std::count(best.begin(), best.end(), '1') * std::count(best.begin(), best.end(), '2') << "\n";
    std::vector<std::string> rows(H);
    for (int i = 0; i < n; i++)
        for (auto& l : layers)
            if (l[i] != '2') { rows[i / W] += l[i] == '1' ? '#' : '.'; break; }
    std::cout << ocr(rows) << "\n";
}
