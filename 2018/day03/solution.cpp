// Paint every claim onto a 1000x1000 grid counting coverage; part 2 is the claim whose cells are all covered once.
#include <cstdio>
#include <iostream>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    FILE* f = fopen(argc > 1 ? argv[1] : "input.txt", "r");
    struct Claim { int id, x, y, w, h; };
    vector<Claim> claims;
    Claim c;
    while (fscanf(f, " #%d @ %d,%d: %dx%d", &c.id, &c.x, &c.y, &c.w, &c.h) == 5) claims.push_back(c);
    const int N = 1000;
    vector<int> grid(N * N, 0);
    for (auto& c : claims)
        for (int i = c.y; i < c.y + c.h; i++)
            for (int j = c.x; j < c.x + c.w; j++) grid[i * N + j]++;
    int over = 0;
    for (int v : grid) over += v > 1;
    cout << over << "\n";
    for (auto& c : claims) {
        bool ok = true;
        for (int i = c.y; i < c.y + c.h && ok; i++)
            for (int j = c.x; j < c.x + c.w; j++)
                if (grid[i * N + j] != 1) { ok = false; break; }
        if (ok) { cout << c.id << "\n"; break; }
    }
}
