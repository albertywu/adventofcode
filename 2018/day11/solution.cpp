// Summed-area table over the 300x300 power grid; check every square size for the maximum total.
#include <climits>
#include <fstream>
#include <iostream>
using namespace std;

const int N = 300;
int sat[N + 1][N + 1];

void best(int lo, int hi, int& bx, int& by, int& bs) {
    int bt = INT_MIN;
    for (int s = lo; s <= hi; s++)
        for (int y = s; y <= N; y++)
            for (int x = s; x <= N; x++) {
                int t = sat[y][x] - sat[y - s][x] - sat[y][x - s] + sat[y - s][x - s];
                if (t > bt) { bt = t; bx = x - s + 1; by = y - s + 1; bs = s; }
            }
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    int serial;
    in >> serial;
    for (int y = 1; y <= N; y++)
        for (int x = 1; x <= N; x++) {
            int rack = x + 10;
            int p = (rack * y + serial) * rack / 100 % 10 - 5;
            sat[y][x] = p + sat[y - 1][x] + sat[y][x - 1] - sat[y - 1][x - 1];
        }
    int x, y, s;
    best(3, 3, x, y, s);
    cout << x << "," << y << "\n";
    best(1, N, x, y, s);
    cout << x << "," << y << "," << s << "\n";
}
