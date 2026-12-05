// Parse the blueprint, simulate the Turing machine on a flat byte tape, count the ones.
#include <cstdio>
#include <fstream>
#include <string>
#include <vector>
using namespace std;

struct Rule { int write, move, next; };

static bool starts(const string &s, const char *p) { return s.rfind(p, 0) == 0; }

int main(int argc, char **argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    Rule rules[26][2] = {};
    int state = 0, curState = 0, curVal = 0, w = 0, mv = 0;
    long steps = 0;
    string raw;
    while (getline(in, raw)) {
        size_t b = raw.find_first_not_of(' ');
        if (b == string::npos) continue;
        string line = raw.substr(b);
        char last = line[line.size() - 2];  // character before the trailing '.' or ':'
        if (starts(line, "Begin in state")) state = last - 'A';
        else if (starts(line, "Perform")) sscanf(line.c_str(), "Perform a diagnostic checksum after %ld steps.", &steps);
        else if (starts(line, "In state")) curState = last - 'A';
        else if (starts(line, "If the current value is")) curVal = last - '0';
        else if (starts(line, "- Write")) w = last - '0';
        else if (starts(line, "- Move")) mv = line.find("right") != string::npos ? 1 : -1;
        else if (starts(line, "- Continue")) rules[curState][curVal] = {w, mv, last - 'A'};
    }
    vector<unsigned char> tape(2 * steps + 3, 0);
    long pos = steps + 1;
    for (long i = 0; i < steps; i++) {
        const Rule &r = rules[state][tape[pos]];
        tape[pos] = r.write;
        pos += r.move;
        state = r.next;
    }
    long ones = 0;
    for (unsigned char v : tape) ones += v;
    printf("%ld\n*\n", ones);
}
