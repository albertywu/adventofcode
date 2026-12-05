// The input program is a hash loop that halts once r0 equals r3 at the single `eqrr 3 0 1` check
// (the only use of r0). Decompiled, with constants read from the input (seed = instruction 7,
// multiplier = instruction 11), each round is:
//   r4 = r3 | 65536; r3 = seed
//   repeat: r3 = ((r3 + (r4 & 255)) & 0xFFFFFF) * mult & 0xFFFFFF; stop if r4 < 256; r4 >>= 8
// The instruction 17-27 loop is just r4 //= 256, so it is replaced by a shift.
// Part 1: r3 at the first check (halts fastest). Part 2: last new r3 before the values repeat
// (halts after the most steps).
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <unordered_set>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    getline(in, line);  // #ip header
    vector<vector<string>> prog;
    while (getline(in, line)) {
        stringstream ss(line);
        vector<string> f;
        string w;
        while (ss >> w) f.push_back(w);
        if (f.size() == 4) prog.push_back(f);
    }
    if (prog[7][0] != "seti" || prog[11][0] != "muli" || prog[28][0] != "eqrr") { cerr << "unexpected program\n"; return 1; }
    long seed = stol(prog[7][1]), mult = stol(prog[11][2]);
    long r3 = 0, first = -1, last = -1;
    unordered_set<long> seen;
    for (;;) {
        long r4 = r3 | 65536;
        r3 = seed;
        for (;;) {
            r3 = (((r3 + (r4 & 255)) & 0xFFFFFF) * mult) & 0xFFFFFF;
            if (r4 < 256) break;
            r4 >>= 8;
        }
        if (first < 0) first = r3;
        if (!seen.insert(r3).second) break;
        last = r3;
    }
    cout << first << "\n" << last << "\n";
}
