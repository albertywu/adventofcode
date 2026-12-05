// Walk the regex with a stack of branch start rooms, recording the distance of each room
// (min of existing, previous room + 1). Part 1: max distance; part 2: rooms >= 1000 doors away.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <utility>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string rx;
    in >> rx;
    map<pair<int, int>, int> dist;
    dist[{0, 0}] = 0;
    vector<pair<int, int>> stack;
    pair<int, int> pos = {0, 0};
    for (size_t i = 1; i + 1 < rx.size(); i++) {
        char ch = rx[i];
        int dx = 0, dy = 0;
        bool mv = true;
        if (ch == 'N') dy = -1;
        else if (ch == 'S') dy = 1;
        else if (ch == 'E') dx = 1;
        else if (ch == 'W') dx = -1;
        else mv = false;
        if (mv) {
            int d = dist[pos];
            pos = {pos.first + dx, pos.second + dy};
            auto it = dist.find(pos);
            if (it == dist.end() || d + 1 < it->second) dist[pos] = d + 1;
        } else if (ch == '(') stack.push_back(pos);
        else if (ch == '|') pos = stack.back();
        else if (ch == ')') { pos = stack.back(); stack.pop_back(); }
    }
    int mx = 0, far = 0;
    for (auto& [p, d] : dist) { mx = max(mx, d); if (d >= 1000) far++; }
    cout << mx << "\n" << far << "\n";
}
