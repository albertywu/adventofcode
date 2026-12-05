// Day 25: text adventure on Intcode. DFS-explore the ship picking up every safe item, walk to the Security
// Checkpoint, then try item subsets (Gray-code order, one drop/take per step) until the floor lets us through.
#include <cstdio>
#include <deque>
#include <fstream>
#include <map>
#include <set>
#include <sstream>
#include <stdexcept>
#include <string>
#include <tuple>
#include <vector>

// Intcode VM: run() executes until halt or until input is needed.
struct VM {
    std::vector<long long> m;
    long long ip = 0, rb = 0;
    std::deque<long long> inp;
    std::vector<long long> out;
    bool halted = false;
    explicit VM(const std::vector<long long>& prog) : m(prog) {}
    long long rd(long long a) const { return a < (long long)m.size() ? m[a] : 0; }
    void wr(long long a, long long x) {
        if (a >= (long long)m.size()) m.resize(a + 16, 0);
        m[a] = x;
    }
    long long addr(int i) const {
        long long d = 1;
        for (int k = 0; k < i + 1; k++) d *= 10;
        long long mode = rd(ip) / d % 10, x = rd(ip + i);
        return mode == 0 ? x : mode == 1 ? ip + i : rb + x;
    }
    long long arg(int i) const { return rd(addr(i)); }
    void run() {
        for (;;) {
            long long op = rd(ip) % 100;
            switch (op) {
                case 99: halted = true; return;
                case 1: wr(addr(3), arg(1) + arg(2)); ip += 4; break;
                case 2: wr(addr(3), arg(1) * arg(2)); ip += 4; break;
                case 3:
                    if (inp.empty()) return;
                    wr(addr(1), inp.front()); inp.pop_front(); ip += 2; break;
                case 4: out.push_back(arg(1)); ip += 2; break;
                case 5: ip = arg(1) != 0 ? arg(2) : ip + 3; break;
                case 6: ip = arg(1) == 0 ? arg(2) : ip + 3; break;
                case 7: wr(addr(3), arg(1) < arg(2)); ip += 4; break;
                case 8: wr(addr(3), arg(1) == arg(2)); ip += 4; break;
                case 9: rb += arg(1); ip += 2; break;
                default: throw std::runtime_error("bad opcode " + std::to_string(op));
            }
        }
    }
};

typedef std::vector<std::string> Strs;
std::vector<long long> progv;
VM* vm;
const std::set<std::string> BAD = {"infinite loop", "giant electromagnet", "molten lava", "escape pod", "photons"};
std::map<std::string, std::string> OPPOSITE = {{"north", "south"}, {"south", "north"}, {"east", "west"}, {"west", "east"}};
std::set<std::string> inventory, visited;
Strs checkpointPath;
std::string exitDir;

std::string run() {
    vm->run();
    std::string text;
    for (long long c : vm->out) text += (char)c;
    vm->out.clear();
    return text;
}

std::string send(const std::string& cmd) {
    for (char c : cmd + "\n") vm->inp.push_back(c);
    return run();
}

std::tuple<std::string, Strs, Strs> parse(const std::string& text) {
    std::string name;
    Strs doors, items;
    int mode = 0;
    std::istringstream is(text);
    std::string line;
    while (std::getline(is, line)) {
        if (line.size() >= 6 && line.compare(0, 3, "== ") == 0 && line.compare(line.size() - 3, 3, " ==") == 0) {
            name = line.substr(3, line.size() - 6);
            doors.clear(); items.clear(); mode = 0;
        } else if (line == "Doors here lead:") mode = 1;
        else if (line == "Items here:") mode = 2;
        else if (line.empty()) mode = 0;
        else if (line.compare(0, 2, "- ") == 0) {
            if (mode == 1) doors.push_back(line.substr(2));
            else if (mode == 2) items.push_back(line.substr(2));
        }
    }
    return {name, doors, items};
}

void explore(const std::string& text, Strs path, const std::string& cameFrom) {
    auto [name, doors, items] = parse(text);
    visited.insert(name);
    if (name == "Security Checkpoint") {
        checkpointPath = path;
        for (auto& d : doors) if (d != cameFrom) { exitDir = d; break; }
        return;
    }
    for (auto& it : items)
        if (!BAD.count(it)) { send("take " + it); inventory.insert(it); }
    for (auto& d : doors) {
        if (d == cameFrom) continue;
        std::string nxt = send(d);
        std::string nextName = std::get<0>(parse(nxt));
        if (!visited.count(nextName) || nextName == "Security Checkpoint") {
            Strs p = path;
            p.push_back(d);
            explore(nxt, p, OPPOSITE[d]);
        }
        send(OPPOSITE[d]);
    }
}

std::string find_code(const std::string& out) {
    size_t k = out.find("typing ");
    if (k == std::string::npos) return "";
    k += 7;
    size_t n = 0;
    while (k + n < out.size() && isdigit((unsigned char)out[k + n])) n++;
    if (n > 0 && out.compare(k + n, 14, " on the keypad") == 0) return out.substr(k, n);
    return "";
}

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    std::string tok;
    while (std::getline(f, tok, ',')) progv.push_back(std::stoll(tok));
    vm = new VM(progv);
    explore(run(), {}, "");
    for (auto& d : checkpointPath) send(d);

    Strs items(inventory.begin(), inventory.end());
    std::set<std::string> held(items.begin(), items.end());
    std::string code;
    for (size_t i = 0; i < (1u << items.size()) && code.empty(); i++) {
        size_t gray = i ^ (i >> 1);
        std::set<std::string> want;
        for (size_t j = 0; j < items.size(); j++) if (gray >> j & 1) want.insert(items[j]);
        for (auto& it : items) if (held.count(it) && !want.count(it)) send("drop " + it);
        for (auto& it : items) if (want.count(it) && !held.count(it)) send("take " + it);
        held = want;
        code = find_code(send(exitDir));
    }
    printf("%s\n*\n", code.c_str());
}
