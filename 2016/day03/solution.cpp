// Count valid triangles (two shorter sides sum > longest): by rows, then by vertical triples of columns.
#include <bits/stdc++.h>
using namespace std;

bool ok(array<int, 3> t) {
    sort(t.begin(), t.end());
    return t[0] + t[1] > t[2];
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<array<int, 3>> rows;
    array<int, 3> r;
    while (in >> r[0] >> r[1] >> r[2]) rows.push_back(r);
    int p1 = 0, p2 = 0;
    for (auto& x : rows) p1 += ok(x);
    for (size_t i = 0; i + 2 < rows.size(); i += 3)
        for (int c = 0; c < 3; c++) p2 += ok({rows[i][c], rows[i + 1][c], rows[i + 2][c]});
    printf("%d\n%d\n", p1, p2);
}
