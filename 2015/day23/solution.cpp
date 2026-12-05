// Straightforward interpreter for the two-register machine; part 2 starts with a=1. Prints register b.
#include <bits/stdc++.h>
using namespace std;
vector<vector<string>> prog;
long long run(long long a) {
    long long r[2] = {a, 0};
    long long pc = 0;
    while (pc >= 0 && pc < (long long)prog.size()) {
        auto& p = prog[pc];
        long long off = 1;
        const string& op = p[0];
        int x = p.size() > 1 && p[1] == "b";
        if (op == "hlf") r[x] /= 2;
        else if (op == "tpl") r[x] *= 3;
        else if (op == "inc") r[x]++;
        else if (op == "jmp") off = stoll(p[1]);
        else if (op == "jie") { if (r[x] % 2 == 0) off = stoll(p[2]); }
        else if (op == "jio") { if (r[x] == 1) off = stoll(p[2]); }
        pc += off;
    }
    return r[1];
}
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(f, line)) {
        if (line.empty()) continue;
        replace(line.begin(), line.end(), ',', ' ');
        istringstream ss(line);
        vector<string> t; string w;
        while (ss >> w) t.push_back(w);
        prog.push_back(t);
    }
    cout << run(0) << "\n" << run(1) << "\n";
}
