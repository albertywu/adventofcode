// Part 1: run the coprocessor program and count mul. Part 2: the program counts composites in b, b+step, ..., c;
// run the init prefix with a=1 to get b and c, read the step from the loop's "sub b -N", then count them directly.
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

struct Ins { string op, x, y; };
static vector<Ins> prog;

static long long val(const long long *regs, const string &x) {
    if (isalpha((unsigned char)x[0])) return regs[x[0] - 'a'];
    return stoll(x);
}

static int run(long long *regs, long long stop_pc) {
    long long pc = 0;
    int muls = 0;
    while (pc >= 0 && pc < (long long)prog.size()) {
        if (pc == stop_pc) break;
        const Ins &i = prog[pc];
        int r = i.x[0] - 'a';
        if (i.op == "set") regs[r] = val(regs, i.y);
        else if (i.op == "sub") regs[r] -= val(regs, i.y);
        else if (i.op == "mul") { regs[r] *= val(regs, i.y); muls++; }
        else if (i.op == "jnz" && val(regs, i.x) != 0) { pc += val(regs, i.y); continue; }
        pc++;
    }
    return muls;
}

static bool composite(long long n) {
    for (long long d = 2; d * d <= n; d++) if (n % d == 0) return true;
    return false;
}

int main(int argc, char **argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) {
        istringstream ss(line);
        Ins i;
        if (ss >> i.op >> i.x >> i.y) prog.push_back(i);
    }
    long long regs[8] = {0};
    cout << run(regs, -1) << "\n";
    long long r2[8] = {0};
    r2[0] = 1;
    run(r2, 8);  // the outer loop starts at "set f 1"
    long long step = -stoll(prog[prog.size() - 2].y);
    int count = 0;
    for (long long n = r2[1]; n <= r2[2]; n += step) if (composite(n)) count++;
    cout << count << "\n";
}
