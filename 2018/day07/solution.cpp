// Topological order picking the alphabetically first ready step; part 2 simulates workers with an event clock.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <set>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

map<char, set<char>> deps;

vector<char> ready(const set<char>& done, const set<char>& started) {
    vector<char> r;
    for (auto& [s, d] : deps) {
        if (started.count(s)) continue;
        if (includes(done.begin(), done.end(), d.begin(), d.end())) r.push_back(s);
    }
    return r;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l;
    while (getline(in, l)) {
        istringstream ss(l);
        vector<string> w;
        string x;
        while (ss >> x) w.push_back(x);
        if (w.size() > 7) {
            deps[w[7][0]].insert(w[1][0]);
            deps[w[1][0]];
        }
    }
    size_t n = deps.size();

    set<char> done;
    string order;
    while (order.size() < n) {
        char s = ready(done, done)[0];
        done.insert(s);
        order += s;
    }
    cout << order << "\n";

    int workers = n > 6 ? 5 : 2, base = n > 6 ? 60 : 0;  // the example uses 2 workers, no base time
    done.clear();
    set<char> started;
    vector<pair<int, char>> running;  // (finish time, step)
    int t = 0;
    while (done.size() < n) {
        auto rd = ready(done, started);
        for (size_t i = 0; i < rd.size() && (int)running.size() < workers; i++) {
            started.insert(rd[i]);
            running.push_back({t + base + rd[i] - 'A' + 1, rd[i]});
        }
        sort(running.begin(), running.end());
        t = running[0].first;
        done.insert(running[0].second);
        running.erase(running.begin());
    }
    cout << t << "\n";
}
