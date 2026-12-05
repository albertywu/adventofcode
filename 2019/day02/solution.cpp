// Intcode (add/mul/halt); part 2 searches noun/verb in 0..99 for the target output.
#include <fstream>
#include <iostream>
#include <vector>

std::vector<long long> prog;

long long run(int noun, int verb) {
    auto m = prog;
    m[1] = noun; m[2] = verb;
    for (size_t ip = 0; m[ip] != 99; ip += 4) {
        long long a = m[ip + 1], b = m[ip + 2], c = m[ip + 3];
        m[c] = m[ip] == 1 ? m[a] + m[b] : m[a] * m[b];
    }
    return m[0];
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    long long v; char ch;
    while (in >> v) { prog.push_back(v); in >> ch; }
    std::cout << run(12, 2) << "\n";
    for (int n = 0; n < 100; n++)
        for (int w = 0; w < 100; w++)
            if (run(n, w) == 19690720) { std::cout << 100 * n + w << "\n"; return 0; }
}
