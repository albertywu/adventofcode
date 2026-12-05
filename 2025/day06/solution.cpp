// Split the worksheet into problems at all-space columns; p1 reads numbers by row, p2 by column.
#include <bits/stdc++.h>
using namespace std;

long long calc(char op, const vector<long long>& v) {
    long long acc = op == '+' ? 0 : 1;
    for (long long n : v) acc = op == '+' ? acc + n : acc * n;
    return acc;
}

long long num(const string& s) { return stoll(s); }  // stoll skips leading spaces

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines;
    string l;
    while (getline(in, l)) lines.push_back(l);
    while (!lines.empty() && lines.back().find_first_not_of(' ') == string::npos) lines.pop_back();
    size_t W = 0;
    for (auto& s : lines) W = max(W, s.size());
    for (auto& s : lines) s.resize(W, ' ');
    int R = lines.size() - 1;
    long long p1 = 0, p2 = 0;
    int start = -1;
    for (size_t x = 0; x <= W; x++) {
        bool blank = true;
        if (x < W)
            for (auto& s : lines) if (s[x] != ' ') blank = false;
        if (!blank && start < 0) start = x;
        if (blank && start >= 0) {
            char op = lines[R][start];
            vector<long long> rows, cols;
            for (int r = 0; r < R; r++) rows.push_back(num(lines[r].substr(start, x - start)));
            for (size_t c = start; c < x; c++) {
                string t;
                for (int r = 0; r < R; r++) t += lines[r][c];
                cols.push_back(num(t));
            }
            p1 += calc(op, rows);
            p2 += calc(op, cols);
            start = -1;
        }
    }
    printf("%lld\n%lld\n", p1, p2);
}
