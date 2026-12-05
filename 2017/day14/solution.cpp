// Build the 128x128 grid from knot hashes (rows keyed "key-N"), count set bits, then count 4-connected regions by flood fill.
#include <array>
#include <fstream>
#include <iostream>
#include <string>
#include <utility>
#include <vector>
using namespace std;

array<int, 16> knotHash(const string& s) {
    vector<int> lengths;
    for (unsigned char c : s) lengths.push_back(c);
    for (int x : {17, 31, 73, 47, 23}) lengths.push_back(x);
    int lst[256];
    for (int i = 0; i < 256; i++) lst[i] = i;
    int pos = 0, skip = 0;
    for (int round = 0; round < 64; round++) {
        for (int ln : lengths) {
            for (int i = 0; i < ln / 2; i++) swap(lst[(pos + i) % 256], lst[(pos + ln - 1 - i) % 256]);
            pos = (pos + ln + skip) % 256;
            skip++;
        }
    }
    array<int, 16> out{};
    for (int i = 0; i < 256; i++) out[i / 16] ^= lst[i];
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string key;
    in >> key;
    static bool grid[128][128];
    int p1 = 0;
    for (int r = 0; r < 128; r++) {
        auto h = knotHash(key + "-" + to_string(r));
        for (int i = 0; i < 16; i++)
            for (int k = 0; k < 8; k++)
                if ((h[i] >> (7 - k)) & 1) { grid[r][i * 8 + k] = true; p1++; }
    }
    int regions = 0;
    for (int r = 0; r < 128; r++)
        for (int c = 0; c < 128; c++) {
            if (!grid[r][c]) continue;
            regions++;
            grid[r][c] = false;
            vector<pair<int, int>> stack{{r, c}};
            while (!stack.empty()) {
                auto [y, x] = stack.back();
                stack.pop_back();
                const int dy[] = {1, -1, 0, 0}, dx[] = {0, 0, 1, -1};
                for (int d = 0; d < 4; d++) {
                    int ny = y + dy[d], nx = x + dx[d];
                    if (ny >= 0 && ny < 128 && nx >= 0 && nx < 128 && grid[ny][nx]) {
                        grid[ny][nx] = false;
                        stack.push_back({ny, nx});
                    }
                }
            }
        }
    cout << p1 << "\n" << regions << "\n";
}
