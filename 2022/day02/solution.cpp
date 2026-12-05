// Rock-paper-scissors as 0/1/2: outcome = (b-a+1)%3; part 2 reads the second column as the outcome instead.
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::string line;
    long p1 = 0, p2 = 0;
    while (std::getline(in, line)) {
        if (line.size() < 3) continue;
        int a = line[0] - 65, b = line[2] - 88;
        p1 += b + 1 + 3 * ((b - a + 4) % 3);
        p2 += (a + b + 2) % 3 + 1 + 3 * b;
    }
    std::cout << p1 << "\n" << p2 << "\n";
}
