// DFS over the cave graph counting paths start->end; big caves repeat, small caves once.
// Part 2 allows a single small cave (not start/end) to be visited twice.
#include <cctype>
#include <fstream>
#include <iostream>
#include <map>
#include <set>
#include <string>
#include <vector>
using namespace std;

map<string, vector<string>> adj;
set<string> seen;

long long count(const string& node, bool twice) {
    if (node == "end") return 1;
    long long total = 0;
    for (auto& nxt : adj[node]) {
        if (nxt == "start") continue;
        bool small = islower((unsigned char)nxt[0]);
        if (small && seen.count(nxt)) {
            if (twice) total += count(nxt, false);
        } else if (small) {
            seen.insert(nxt);
            total += count(nxt, twice);
            seen.erase(nxt);
        } else {
            total += count(nxt, twice);
        }
    }
    return total;
}

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string l;
    while (f >> l) {
        size_t d = l.find('-');
        string a = l.substr(0, d), b = l.substr(d + 1);
        adj[a].push_back(b);
        adj[b].push_back(a);
    }
    seen.insert("start");
    cout << count("start", false) << "\n" << count("start", true) << "\n";
}
