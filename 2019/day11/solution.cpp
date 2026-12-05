// Intcode hull-painting robot: part 1 counts painted panels from a black start, part 2 starts on white and OCRs the painted panels.
#include <algorithm>
#include <deque>
#include <fstream>
#include <iostream>
#include <map>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

// Intcode computer: run() executes until halt or until it needs input that is not queued.
struct Intcode {
    std::vector<long long> mem;
    size_t ip = 0;
    long long rel = 0;
    std::deque<long long> inputs;
    std::vector<long long> outputs;
    bool halted = false;

    explicit Intcode(const std::vector<long long>& prog) : mem(prog) {}

    // Address of the n-th parameter (1-based) of the current instruction.
    size_t addr(int n) {
        long long div = 1;
        for (int i = 0; i < n + 1; i++) div *= 10;
        int mode = mem[ip] / div % 10;
        size_t p = ip + n;
        size_t a = mode == 0 ? mem[p] : mode == 1 ? p : mem[p] + rel;
        if (a >= mem.size()) mem.resize(a + 1, 0);
        return a;
    }

    void run() {
        for (;;) {
            int op = mem[ip] % 100;
            if (op == 99) { halted = true; return; }
            if (op == 1 || op == 2 || op == 7 || op == 8) {
                size_t a = addr(1), b = addr(2), c = addr(3);
                long long x = mem[a], y = mem[b];
                mem[c] = op == 1 ? x + y : op == 2 ? x * y : op == 7 ? x < y : x == y;
                ip += 4;
            } else if (op == 3) {
                if (inputs.empty()) return;
                mem[addr(1)] = inputs.front();
                inputs.pop_front();
                ip += 2;
            } else if (op == 4) {
                outputs.push_back(mem[addr(1)]);
                ip += 2;
            } else if (op == 5 || op == 6) {
                size_t a = addr(1), b = addr(2);
                if ((mem[a] != 0) == (op == 5)) ip = mem[b]; else ip += 3;
            } else if (op == 9) {
                rel += mem[addr(1)];
                ip += 2;
            } else {
                throw std::runtime_error("bad opcode " + std::to_string(op));
            }
        }
    }
};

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

using Pt = std::pair<int, int>;

// Run the robot; return the color of every panel it painted.
std::map<Pt, int> paint(const std::vector<long long>& prog, int startColor) {
    Intcode cpu(prog);
    std::map<Pt, int> panels;
    int x = 0, y = 0, dx = 0, dy = -1, color = startColor;
    for (;;) {
        cpu.inputs.push_back(color);
        cpu.run();
        if (cpu.outputs.empty()) return panels;
        int paintColor = cpu.outputs[0], turn = cpu.outputs[1];
        cpu.outputs.clear();
        panels[{x, y}] = paintColor;
        if (turn == 0) { int t = dx; dx = dy; dy = -t; }  // turn left / right (y grows downward)
        else { int t = dx; dx = -dy; dy = t; }
        x += dx; y += dy;
        auto it = panels.find({x, y});
        color = it == panels.end() ? 0 : it->second;
        if (cpu.halted) return panels;
    }
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<long long> prog;
    long long v; char ch;
    while (in >> v) { prog.push_back(v); in >> ch; }
    std::cout << paint(prog, 0).size() << "\n";
    auto panels = paint(prog, 1);
    int x0 = 1 << 30, x1 = -(1 << 30), y0 = 1 << 30, y1 = -(1 << 30);
    for (auto& [p, c] : panels)
        if (c == 1) { x0 = std::min(x0, p.first); x1 = std::max(x1, p.first); y0 = std::min(y0, p.second); y1 = std::max(y1, p.second); }
    int width = (x1 - x0 + 5) / 5 * 5;
    std::vector<std::string> rows;
    for (int y = y0; y <= y1; y++) {
        std::string row;
        for (int x = x0; x < x0 + width; x++) {
            auto it = panels.find({x, y});
            row += it != panels.end() && it->second == 1 ? '#' : '.';
        }
        rows.push_back(row);
    }
    std::cout << ocr(rows) << "\n";
}
