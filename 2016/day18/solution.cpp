// The four trap rules reduce to: new tile is a trap iff left != right. Count safe tiles over N rows.
#include <cstdio>
#include <fstream>
#include <string>
#include <vector>
using namespace std;

static long long safeTiles(const string& first, int rows) {
    size_t w = first.size();
    vector<int> row(w), next(w);
    for (size_t i = 0; i < w; i++) row[i] = first[i] == '^';
    long long safe = 0;
    for (int r = 0; r < rows; r++) {
        for (size_t i = 0; i < w; i++) {
            safe += 1 - row[i];
            next[i] = (i > 0 ? row[i - 1] : 0) ^ (i + 1 < w ? row[i + 1] : 0);
        }
        row.swap(next);
    }
    return safe;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string first; in >> first;
    printf("%lld\n%lld\n", safeTiles(first, 40), safeTiles(first, 400000));
}
