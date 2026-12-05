// The program is 14 near-identical blocks: "div z 1" blocks push (digit index, add-y constant), "div z 26" blocks pop
// and force digit[j] = digit[i] + push_const + check_const. Solve each pair independently for max and min.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines;
    string line;
    while (getline(in, line))
        if (!line.empty()) lines.push_back(line);
    auto arg = [&](int n) {
        istringstream ss(lines[n]);
        string a, b;
        int v;
        ss >> a >> b >> v;
        return v;
    };
    vector<pair<int, int>> stack;
    int hi[14] = {}, lo[14] = {};
    for (int k = 0; k < 14; k++) {
        int div = arg(18 * k + 4), check = arg(18 * k + 5), c = arg(18 * k + 15);
        if (div == 1) { stack.push_back({k, c}); continue; }
        auto [i, pc] = stack.back();
        stack.pop_back();
        int d = pc + check;  // digit[k] = digit[i] + d
        hi[i] = min(9, 9 - d); hi[k] = hi[i] + d;
        lo[i] = max(1, 1 - d); lo[k] = lo[i] + d;
    }
    for (int* v : {hi, lo}) {
        for (int k = 0; k < 14; k++) cout << v[k];
        cout << "\n";
    }
}
