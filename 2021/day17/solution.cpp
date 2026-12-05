// Brute-force simulation over all plausible initial velocities (bounded by the target box).
#include <algorithm>
#include <fstream>
#include <iostream>
#include <regex>
#include <sstream>
#include <string>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    stringstream ss;
    ss << in.rdbuf();
    string s = ss.str();
    regex re("-?\\d+");
    int n[4], k = 0;
    for (sregex_iterator it(s.begin(), s.end(), re), end; it != end && k < 4; ++it) n[k++] = stoi(it->str());
    int x0 = n[0], x1 = n[1], y0 = n[2], y1 = n[3];
    int best = -(1 << 30), count = 0;
    for (int vx0 = 0; vx0 <= x1; vx0++)
        for (int vy0 = y0; vy0 <= -y0; vy0++) {
            int x = 0, y = 0, top = 0, vx = vx0, vy = vy0;
            while (x <= x1 && y >= y0) {
                x += vx; y += vy; top = max(top, y);
                if (vx > 0) vx--;
                vy--;
                if (x >= x0 && x <= x1 && y >= y0 && y <= y1) {
                    count++;
                    best = max(best, top);
                    break;
                }
            }
        }
    cout << best << "\n" << count << "\n";
}
