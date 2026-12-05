// Run the dance once for part 1; for part 2 find the cycle length of the repeated dance and use 10^9 mod cycle.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

vector<string> moves;
int n = 16;

string dance(string p) {
    for (auto& m : moves) {
        if (m[0] == 's') {
            int k = stoi(m.substr(1)) % n;
            rotate(p.begin(), p.begin() + (n - k), p.end());
        } else if (m[0] == 'x') {
            int a, b;
            sscanf(m.c_str() + 1, "%d/%d", &a, &b);
            swap(p[a], p[b]);
        } else {
            swap(p[p.find(m[1])], p[p.find(m[3])]);
        }
    }
    return p;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    if (argc > 2) n = atoi(argv[2]);
    string text, tok;
    getline(in, text);
    stringstream ss(text);
    while (getline(ss, tok, ',')) moves.push_back(tok);
    string start = string("abcdefghijklmnop").substr(0, n);
    vector<string> seen{start};
    string s = start;
    for (;;) {
        s = dance(s);
        if (s == start) break;
        seen.push_back(s);
    }
    cout << dance(start) << "\n" << seen[1000000000 % seen.size()] << "\n";
}
