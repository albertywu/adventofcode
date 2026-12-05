// Simulate carts tick by tick in (row, col) order; crashed carts are removed immediately.
// Part 1: first crash position; part 2: position of the last surviving cart after its tick.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

struct Cart { int r, c, d, t; bool dead; };

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> grid;
    string line;
    while (getline(in, line)) if (!line.empty()) grid.push_back(line);
    const int dr[4] = {-1, 0, 1, 0}, dc[4] = {0, 1, 0, -1};
    const int slash[4] = {1, 0, 3, 2}, back[4] = {3, 2, 1, 0}, turn[3] = {3, 0, 1};
    vector<Cart> carts;
    for (int r = 0; r < (int)grid.size(); r++)
        for (int c = 0; c < (int)grid[r].size(); c++) {
            size_t d = string("^>v<").find(grid[r][c]);
            if (d != string::npos) {
                carts.push_back({r, c, (int)d, 0, false});
                grid[r][c] = d % 2 ? '-' : '|';
            }
        }
    string first;
    while (carts.size() > 1) {
        sort(carts.begin(), carts.end(), [](const Cart& a, const Cart& b) { return a.r != b.r ? a.r < b.r : a.c < b.c; });
        for (size_t i = 0; i < carts.size(); i++) {
            Cart& k = carts[i];
            if (k.dead) continue;
            k.r += dr[k.d];
            k.c += dc[k.d];
            char t = grid[k.r][k.c];
            if (t == '/') k.d = slash[k.d];
            else if (t == '\\') k.d = back[k.d];
            else if (t == '+') { k.d = (k.d + turn[k.t % 3]) % 4; k.t++; }
            for (size_t j = 0; j < carts.size(); j++)
                if (j != i && !carts[j].dead && carts[j].r == k.r && carts[j].c == k.c) {
                    carts[j].dead = k.dead = true;
                    if (first.empty()) first = to_string(k.c) + "," + to_string(k.r);
                    break;
                }
        }
        carts.erase(remove_if(carts.begin(), carts.end(), [](const Cart& k) { return k.dead; }), carts.end());
    }
    cout << first << "\n" << carts[0].c << "," << carts[0].r << "\n";
}
