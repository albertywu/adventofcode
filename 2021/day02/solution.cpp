// Part 1: forward/down/up move position directly. Part 2: down/up change aim, forward also changes depth by aim*x.
#include <fstream>
#include <iostream>
#include <string>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string c;
    long long x, h = 0, d = 0, h2 = 0, d2 = 0, aim = 0;
    while (f >> c >> x) {
        if (c == "forward") { h += x; h2 += x; d2 += aim * x; }
        else if (c == "down") { d += x; aim += x; }
        else { d -= x; aim -= x; }
    }
    cout << h * d << "\n" << h2 * d2 << "\n";
}
