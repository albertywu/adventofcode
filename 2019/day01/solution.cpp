// Fuel = mass/3-2; part 2 repeats on the fuel itself until non-positive.
#include <fstream>
#include <iostream>

long long fuel(long long m) { return m / 3 - 2; }
long long total(long long m) {
    long long t = 0;
    for (long long f = fuel(m); f > 0; f = fuel(f)) t += f;
    return t;
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    long long m, p1 = 0, p2 = 0;
    while (in >> m) { p1 += fuel(m); p2 += total(m); }
    std::cout << p1 << "\n" << p2 << "\n";
}
