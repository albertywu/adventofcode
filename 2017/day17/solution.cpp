// Part 1: simulate 2017 insertions in a vector. Part 2: 0 stays at index 0, so only track insertions landing at index 1.
#include <fstream>
#include <iostream>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    int step;
    in >> step;
    vector<int> buf{0};
    int pos = 0;
    for (int v = 1; v <= 2017; v++) {
        pos = (pos + step) % buf.size() + 1;
        buf.insert(buf.begin() + pos, v);
    }
    for (size_t i = 0; i < buf.size(); i++)
        if (buf[i] == 2017) cout << buf[(i + 1) % buf.size()] << "\n";
    int after0 = 0;
    pos = 0;
    for (int v = 1; v <= 50000000; v++) {
        pos = (pos + step) % v + 1;
        if (pos == 1) after0 = v;
    }
    cout << after0 << "\n";
}
