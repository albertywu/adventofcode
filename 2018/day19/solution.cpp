// Opcode machine with a bound instruction pointer. Part 1: run the program to halt.
// Part 2: with r0=1 the program first computes a big target number into a register (init code),
// then loops to sum its divisors. Run until the main loop is entered (ip back at 1), take the
// largest register as the target, and sum its divisors directly.
#include <algorithm>
#include <array>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

struct Ins { string op; long a, b; int c; };
using Regs = array<long, 6>;

void execute(const Ins& i, Regs& r) {
    long ra = (i.a >= 0 && i.a < 6) ? r[i.a] : 0, rb = (i.b >= 0 && i.b < 6) ? r[i.b] : 0;
    long a = i.a, b = i.b, v = 0;
    const string& o = i.op;
    if (o == "addr") v = ra + rb;
    else if (o == "addi") v = ra + b;
    else if (o == "mulr") v = ra * rb;
    else if (o == "muli") v = ra * b;
    else if (o == "banr") v = ra & rb;
    else if (o == "bani") v = ra & b;
    else if (o == "borr") v = ra | rb;
    else if (o == "bori") v = ra | b;
    else if (o == "setr") v = ra;
    else if (o == "seti") v = a;
    else if (o == "gtir") v = a > rb;
    else if (o == "gtri") v = ra > b;
    else if (o == "gtrr") v = ra > rb;
    else if (o == "eqir") v = a == rb;
    else if (o == "eqri") v = ra == b;
    else if (o == "eqrr") v = ra == rb;
    r[i.c] = v;
}

Regs run(const vector<Ins>& prog, int ipreg, long r0, bool stopAtLoop) {
    Regs r = {r0, 0, 0, 0, 0, 0};
    long ip = 0, steps = 0;
    while (ip >= 0 && ip < (long)prog.size()) {
        if (stopAtLoop && ip == 1 && steps > 1) return r;
        r[ipreg] = ip;
        execute(prog[ip], r);
        ip = r[ipreg] + 1;
        steps++;
    }
    return r;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line, tag;
    int ipreg;
    getline(in, line);
    stringstream(line) >> tag >> ipreg;
    vector<Ins> prog;
    while (getline(in, line)) {
        stringstream ss(line);
        Ins i;
        if (ss >> i.op >> i.a >> i.b >> i.c) prog.push_back(i);
    }
    cout << run(prog, ipreg, 0, false)[0] << "\n";
    Regs r = run(prog, ipreg, 1, true);
    long n = *max_element(r.begin(), r.end()), sum = 0;
    for (long d = 1; d <= n; d++) if (n % d == 0) sum += d;
    cout << sum << "\n";
}
