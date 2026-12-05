// Simulate gates by memoised evaluation. Part 2: find wires violating ripple-carry adder rules.
#include <bits/stdc++.h>
using namespace std;

struct Gate { string a, op, b, c; };
map<string, long long> vals;
map<string, Gate> byOut;

long long ev(const string& w) {
    auto it = vals.find(w);
    if (it != vals.end()) return it->second;
    Gate g = byOut[w];
    long long x = ev(g.a), y = ev(g.b);
    long long r = g.op == "AND" ? (x & y) : g.op == "OR" ? (x | y) : (x ^ y);
    return vals[w] = r;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line) && !line.empty()) {
        vals[line.substr(0, line.find(':'))] = line.back() - '0';
    }
    vector<Gate> gates;
    while (getline(in, line)) {
        if (line.empty()) continue;
        istringstream ss(line);
        Gate g; string arrow;
        ss >> g.a >> g.op >> g.b >> arrow >> g.c;
        gates.push_back(g);
        byOut[g.c] = g;
    }
    vector<string> zs;
    for (auto& [w, g] : byOut) if (w[0] == 'z') zs.push_back(w);
    sort(zs.begin(), zs.end());
    long long r = 0;
    for (auto& z : zs) r |= ev(z) << stoi(z.substr(1));
    cout << r << "\n";
    string last = zs.back();
    auto xy = [](const string& w) { return w[0] == 'x' || w[0] == 'y'; };
    auto first = [](const string& a, const string& b) {
        return (a == "x00" && b == "y00") || (a == "y00" && b == "x00");
    };
    set<string> bad;
    for (auto& g : gates) {
        bool hasXor = false, hasOr = false;
        for (auto& h : gates)
            if (h.a == g.c || h.b == g.c) {
                hasXor |= h.op == "XOR";
                hasOr |= h.op == "OR";
            }
        if (g.c[0] == 'z' && g.c != last && g.op != "XOR") bad.insert(g.c);
        if (g.op == "XOR" && !xy(g.a) && g.c[0] != 'z') bad.insert(g.c);
        if (g.op == "XOR" && xy(g.a) && !first(g.a, g.b) && !hasXor) bad.insert(g.c);
        if (g.op == "AND" && !first(g.a, g.b) && !hasOr) bad.insert(g.c);
    }
    if (byOut[last].op != "OR") bad.insert(last);
    string out;
    for (auto& w : bad) out += (out.empty() ? "" : ",") + w;
    cout << out << "\n";
}
